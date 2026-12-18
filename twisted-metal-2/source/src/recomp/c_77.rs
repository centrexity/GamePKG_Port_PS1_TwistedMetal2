// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014B2D0 {
        if v_pc >= 0x8014A7CC && v_pc <= 0x8014A898 { f_8014a7cc(p); return; }
        if v_pc >= 0x8014A89C && v_pc <= 0x8014A984 { f_8014a89c(p); return; }
        if v_pc >= 0x8014A98C && v_pc <= 0x8014AA70 { f_8014a98c(p); return; }
        if v_pc >= 0x8014AA80 && v_pc <= 0x8014ACB8 { f_8014aa80(p); return; }
        if v_pc >= 0x8014ACD0 && v_pc <= 0x8014AE14 { f_8014acd0(p); return; }
        if v_pc >= 0x8014AE24 && v_pc <= 0x8014AFF0 { f_8014ae24(p); return; }
        if v_pc >= 0x8014AFF8 && v_pc <= 0x8014B17C { f_8014aff8(p); return; }
        if v_pc >= 0x8014B184 && v_pc <= 0x8014B2C8 { f_8014b184(p); return; }
    } else {
        if v_pc >= 0x8014B2D0 && v_pc <= 0x8014B45C { f_8014b2d0(p); return; }
        if v_pc >= 0x8014B46C && v_pc <= 0x8014B698 { f_8014b46c(p); return; }
        if v_pc >= 0x8014B6E8 && v_pc <= 0x8014B95C { f_8014b6e8(p); return; }
        if v_pc >= 0x8014B978 && v_pc <= 0x8014BBCC { f_8014b978(p); return; }
        if v_pc >= 0x8014BC20 && v_pc <= 0x8014BDF4 { f_8014bc20(p); return; }
        if v_pc >= 0x8014BE00 && v_pc <= 0x8014BF1C { f_8014be00(p); return; }
        if v_pc >= 0x8014BF30 && v_pc <= 0x8014C178 { f_8014bf30(p); return; }
        if v_pc >= 0x8014C19C && v_pc <= 0x8014C440 { f_8014c19c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014a7cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A7CC => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014A7D8;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A7B8;
                return;
            }
            0x8014A7D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014A7F8 } else { 0x8014A7E4 };
            }
            0x8014A7E4 => {
                p.cycles += 2;
                p.r[31] = 0x8014A7EC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A7B8;
                return;
            }
            0x8014A7EC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8014A820 } else { 0x8014A7F8 };
            }
            0x8014A7F8 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014A81C;
            }
            0x8014A800 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 12;
                p.pc = if b_taken { 0x8014A818 } else { 0x8014A810 };
            }
            0x8014A810 => {
                p.cycles += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 12;
                p.pc = 0x8014A818;
            }
            0x8014A818 => {
                p.cycles += 1;
                p.r[16] = p.r[16] & 0x1;
                p.pc = 0x8014A81C;
            }
            0x8014A81C => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014A820;
            }
            0x8014A820 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A834 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014A87C } else { 0x8014A848 };
            }
            0x8014A848 => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014A854;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A834;
                return;
            }
            0x8014A854 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014A874 } else { 0x8014A860 };
            }
            0x8014A860 => {
                p.cycles += 2;
                p.r[31] = 0x8014A868;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A834;
                return;
            }
            0x8014A868 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8014A89C } else { 0x8014A874 };
                if b_taken { return; }
            }
            0x8014A874 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014A898;
            }
            0x8014A87C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 14;
                p.pc = if b_taken { 0x8014A894 } else { 0x8014A88C };
            }
            0x8014A88C => {
                p.cycles += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 14;
                p.pc = 0x8014A894;
            }
            0x8014A894 => {
                p.cycles += 1;
                p.r[16] = p.r[16] & 0x1;
                p.pc = 0x8014A898;
            }
            0x8014A898 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014A89C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a89c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A89C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A8B0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014A8F8 } else { 0x8014A8C4 };
            }
            0x8014A8C4 => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014A8D0;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A8B0;
                return;
            }
            0x8014A8D0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014A8F0 } else { 0x8014A8DC };
            }
            0x8014A8DC => {
                p.cycles += 2;
                p.r[31] = 0x8014A8E4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A8B0;
                return;
            }
            0x8014A8E4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8014A918 } else { 0x8014A8F0 };
            }
            0x8014A8F0 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014A914;
            }
            0x8014A8F8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 15;
                p.pc = if b_taken { 0x8014A910 } else { 0x8014A908 };
            }
            0x8014A908 => {
                p.cycles += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 15;
                p.pc = 0x8014A910;
            }
            0x8014A910 => {
                p.cycles += 1;
                p.r[16] = p.r[16] & 0x1;
                p.pc = 0x8014A914;
            }
            0x8014A914 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014A918;
            }
            0x8014A918 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A92C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014A974 } else { 0x8014A940 };
            }
            0x8014A940 => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014A94C;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A92C;
                return;
            }
            0x8014A94C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014A96C } else { 0x8014A958 };
            }
            0x8014A958 => {
                p.cycles += 2;
                p.r[31] = 0x8014A960;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A92C;
                return;
            }
            0x8014A960 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8014A994 } else { 0x8014A96C };
                if b_taken { return; }
            }
            0x8014A96C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014A990;
                return;
            }
            0x8014A974 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 13;
                p.pc = if b_taken { 0x8014A98C } else { 0x8014A984 };
                if b_taken { return; }
            }
            0x8014A984 => {
                p.cycles += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 13;
                p.pc = 0x8014A98C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a98c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A98C => {
                p.cycles += 1;
                p.r[16] = p.r[16] & 0x1;
                p.pc = 0x8014A990;
            }
            0x8014A990 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014A994;
            }
            0x8014A994 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A9A8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014A9F0 } else { 0x8014A9BC };
            }
            0x8014A9BC => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014A9C8;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A9A8;
                return;
            }
            0x8014A9C8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014A9E8 } else { 0x8014A9D4 };
            }
            0x8014A9D4 => {
                p.cycles += 2;
                p.r[31] = 0x8014A9DC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A9A8;
                return;
            }
            0x8014A9DC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x41;
                p.pc = if b_taken { 0x8014AA10 } else { 0x8014A9E8 };
            }
            0x8014A9E8 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014AA0C;
            }
            0x8014A9F0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] & 0x940;
                p.pc = if b_taken { 0x8014AA08 } else { 0x8014AA00 };
            }
            0x8014AA00 => {
                p.cycles += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] & 0x940;
                p.pc = 0x8014AA08;
            }
            0x8014AA08 => {
                p.cycles += 1;
                p.r[16] = if 0u32 < p.r[16] { 1 } else { 0 };
                p.pc = 0x8014AA0C;
            }
            0x8014AA0C => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x41;
                p.pc = 0x8014AA10;
            }
            0x8014AA10 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014AA24 => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0xF;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014AA48 } else { 0x8014AA38 };
            }
            0x8014AA38 => {
                p.cycles += 4;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D84)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFF80);
                p.pc = 0x8014AA48;
            }
            0x8014AA48 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x10;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x8014AA64 } else { 0x8014AA54 };
            }
            0x8014AA54 => {
                p.cycles += 4;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D85)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFF80);
                p.pc = 0x8014AA64;
            }
            0x8014AA64 => {
                p.cycles += 3;
                p.r[2] = p.r[3] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x8014AA70 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000012);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014aa80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014AA80 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000013);
                p.pc = j_tgt;
                return;
            }
            0x8014AA90 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000014);
                p.pc = j_tgt;
                return;
            }
            0x8014AAA0 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000710), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000374), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014AAB0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = if p.r[8] < 0x00000023 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8014AAD4 } else { 0x8014AAC8 };
            }
            0x8014AAC8 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000370));
                p.r[2] = p.r[8] << 3;
                p.pc = 0x8014AADC;
            }
            0x8014AAD4 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000374));
                p.r[2] = p.r[8] << 3;
                p.pc = 0x8014AADC;
            }
            0x8014AADC => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[9]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000070C));
                                p.r[2] = if (p.r[3] as i32) < 320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8014AB3C } else { 0x8014AB30 };
            }
            0x8014AB30 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000070C), p.r[2]);
                p.pc = 0x8014AB4C;
            }
            0x8014AB3C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000EDC);
                p.r[31] = 0x8014AB4C;
                p.pc = 0x801388A8;
                return;
            }
            0x8014AB4C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014AB5C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000070C));
                                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x0000070C), p.r[5]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if p.r[5] < 0x00000023 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014ABEC } else { 0x8014AB74 };
            }
            0x8014AB74 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 3;
                p.pc = if b_taken { 0x8014AB88 } else { 0x8014AB7C };
            }
            0x8014AB7C => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000370));
                p.pc = 0x8014AB8C;
            }
            0x8014AB88 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000374));
                p.pc = 0x8014AB8C;
            }
            0x8014AB8C => {
                p.cycles += 24;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[4].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.w32(p.r[4].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000014));
                                p.w32(p.r[4].wrapping_add(0x00000014), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8014ABEC;
            }
            0x8014ABEC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000070C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014ABF8 => {
                p.cycles += 42;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFEF0);
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[22]);
                p.r[22] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000010C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000104), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000FC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000F4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000F0C);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[4]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000374));
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x00000F18);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[5]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000014));
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[5]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000001C));
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[4]);
                p.r[6] = p.r[29].wrapping_add(0x00000068);
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                p.pc = if b_taken { 0x8014ACB8 } else { 0x8014ACA0 };
            }
            0x8014ACA0 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000F38);
                p.r[31] = 0x8014ACB0;
                p.pc = 0x801388A8;
                return;
            }
            0x8014ACB0 => {
                p.cycles += 2;
                p.pc = 0x8014B2FC;
                return;
            }
            0x8014ACB8 => {
                p.cycles += 6;
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000070C), 0u32);
                p.r[31] = 0x8014ACD0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014AAB0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014acd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014ACD0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x20;
                p.r[31] = 0x8014ACE4;
                p.r[21] = 0u32 | 0x1;
                p.pc = 0x80138878;
                return;
            }
            0x8014ACE4 => {
                p.cycles += 2;
                p.r[31] = 0x8014ACEC;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x8014AB5C;
                return;
            }
            0x8014ACEC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8014B2FC } else { 0x8014ACF4 };
                if b_taken { return; }
            }
            0x8014ACF4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8014B18C } else { 0x8014AD14 };
                if b_taken { return; }
            }
            0x8014AD14 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000F8C));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014AD2C => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[31] = 0x8014AD38;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014D4CC;
                return;
            }
            0x8014AD38 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014AD44 => {
                p.cycles += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014AD60 };
                if b_taken { return; }
            }
            0x8014AD60 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014AD64;
            }
            0x8014AD64 => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AD7C;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014AD7C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014AD64 } else { 0x8014AD90 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014AD90 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014AD98 => {
                p.cycles += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[17] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014ADB4 };
                if b_taken { return; }
            }
            0x8014ADB4 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014ADB8;
            }
            0x8014ADB8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014ADD8;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014ADD8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014ADB8 } else { 0x8014ADEC };
                if p.cycles >= p.next_event { return; }
            }
            0x8014ADEC => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014ADF4 => {
                p.cycles += 7;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[3] != p.r[21];
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = if b_taken { 0x8014AE14 } else { 0x8014AE10 };
            }
            0x8014AE10 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[21] as u8);
                p.pc = 0x8014AE14;
            }
            0x8014AE14 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != p.r[21];
                p.pc = if b_taken { 0x8014AE2C } else { 0x8014AE24 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ae24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014AE24 => {
                p.cycles += 2;
                p.r[31] = 0x8014AE2C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151830;
                return;
            }
            0x8014AE2C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014AE3C };
                if b_taken { return; }
            }
            0x8014AE3C => {
                p.cycles += 1;
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014AE40;
            }
            0x8014AE40 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AE60;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014AE60 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014AE40 } else { 0x8014AE74 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014AE74 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014AE7C => {
                p.cycles += 21;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[19] = p.r[4] & 0xFFFF;
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014AED0 };
                if b_taken { return; }
            }
            0x8014AED0 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014AED4;
            }
            0x8014AED4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AEF4;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014AEF4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014AED4 } else { 0x8014AF08 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014AF08 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014AF10 => {
                p.cycles += 24;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[9] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[7]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.r[8] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[16] = p.r[18].wrapping_add(0x00000004);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[19] = p.r[9] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[31] = 0x8014AF70;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8014AF70 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[29].wrapping_add(0x00000098);
                p.r[31] = 0x8014AF80;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140984;
                return;
            }
            0x8014AF80 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014AF94;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80140410;
                return;
            }
            0x8014AF94 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[5] << 5;
                p.r[31] = 0x8014AFAC;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80149970;
                return;
            }
            0x8014AFAC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014AFBC };
                if b_taken { return; }
            }
            0x8014AFBC => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014AFC0;
            }
            0x8014AFC0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AFDC;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014AFDC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014AFC0 } else { 0x8014AFF0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014AFF0 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014aff8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014AFF8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014B00C => {
                p.cycles += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014B028 };
                if b_taken { return; }
            }
            0x8014B028 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014B02C;
            }
            0x8014B02C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014B04C;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014B04C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014B02C } else { 0x8014B060 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B060 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014B068 => {
                p.cycles += 11;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[17] = p.r[29].wrapping_add(0x00000050);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8014B094;
                p.r[19] = p.r[3] & 0xFFFF;
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014B094 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014B0B4;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014B0B4 => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            0x8014B0BC => {
                p.cycles += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[6] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B10C } else { 0x8014B0D8 };
            }
            0x8014B0D8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B0F0 } else { 0x8014B0EC };
            }
            0x8014B0EC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8014B0F0;
            }
            0x8014B0F0 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[5]);
                p.pc = 0x8014B138;
            }
            0x8014B10C => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.pc = if b_taken { 0x8014B138 } else { 0x8014B114 };
            }
            0x8014B114 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[4]);
                p.pc = 0x8014B138;
            }
            0x8014B138 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B1A8 } else { 0x8014B148 };
                if b_taken { return; }
            }
            0x8014B148 => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014B14C;
            }
            0x8014B14C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[31] = 0x8014B168;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x8014AAB0;
                return;
            }
            0x8014B168 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014B14C } else { 0x8014B17C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B17C => {
                p.cycles += 2;
                p.pc = 0x8014B1A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b184(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014B184 => {
                p.cycles += 2;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014B1A8;
            }
            0x8014B18C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000F6C);
                p.r[31] = 0x8014B1A8;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x8014B1A8 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x8014ACE4 } else { 0x8014B1B0 };
                if b_taken { return; }
            }
            0x8014B1B0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[6] = p.r[2].wrapping_sub(p.r[20]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x8014B1F8 } else { 0x8014B1C4 };
            }
            0x8014B1C4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B1DC } else { 0x8014B1D8 };
            }
            0x8014B1D8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8014B1DC;
            }
            0x8014B1DC => {
                p.cycles += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.pc = 0x8014B234;
            }
            0x8014B1F8 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.pc = if b_taken { 0x8014B21C } else { 0x8014B200 };
            }
            0x8014B200 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                p.pc = 0x8014B228;
            }
            0x8014B21C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = 0x8014B228;
            }
            0x8014B228 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[4]);
                p.pc = 0x8014B234;
            }
            0x8014B234 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8014B2C8 } else { 0x8014B250 };
            }
            0x8014B250 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x8014B28C } else { 0x8014B258 };
            }
            0x8014B258 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B270 } else { 0x8014B26C };
            }
            0x8014B26C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8014B270;
            }
            0x8014B270 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[5]);
                p.pc = 0x8014B2B8;
            }
            0x8014B28C => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.pc = if b_taken { 0x8014B2B8 } else { 0x8014B294 };
            }
            0x8014B294 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[4]);
                p.pc = 0x8014B2B8;
            }
            0x8014B2B8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = 0x8014B2D0;
                return;
            }
            0x8014B2C8 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.pc = 0x8014B2D0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b2d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014B2D0 => {
                p.cycles += 4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014B2E0;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8014B2E0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[4] = p.r[19].wrapping_add(0u32);
                let j_tgt = p.r[22];
                p.r[31] = 0x8014B2F4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x8014B2F4 => {
                p.cycles += 2;
                p.pc = 0x8014ACE4;
                return;
            }
            0x8014B2FC => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000010C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000104));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000FC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000F4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[29] = p.r[29].wrapping_add(0x00000110);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B328 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801A0000;
                p.r[16] = p.r[16].wrapping_add(0x00003D64);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x8014B34C;
            }
            0x8014B34C => {
                p.cycles += 2;
                p.r[31] = 0x8014B354;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8014952C;
                return;
            }
            0x8014B354 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8014B360;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80149444;
                return;
            }
            0x8014B360 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[31] = 0x8014B370;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x8014B370 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x00003D68), 0u32);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x8014B34C } else { 0x8014B388 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B388 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x678;
                p.pc = 0x8014B38C;
            }
            0x8014B38C => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003E70), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDD8);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8014B38C } else { 0x8014B3A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B3A4 => {
                p.cycles += 2;
                p.r[31] = 0x8014B3AC;
                p.pc = 0x8014952C;
                return;
            }
            0x8014B3AC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000714), p.r[2]);
                p.r[31] = 0x8014B3B8;
                p.pc = 0x8014952C;
                return;
            }
            0x8014B3B8 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000714));
                p.w32(p.r[28].wrapping_add(0x00000718), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B3E0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = 0x8014B3F8;
            }
            0x8014B3F8 => {
                p.cycles += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003D64));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00003D68), 0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8014B420;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x8014B420 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x678;
                p.pc = if b_taken { 0x8014B3F8 } else { 0x8014B42C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B42C => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003E70), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDD8);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8014B42C } else { 0x8014B444 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B444 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B45C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014B46C;
                p.pc = 0x8014B940;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b46c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014B46C => {
                p.cycles += 2;
                p.r[31] = 0x8014B474;
                p.pc = 0x8014BF3C;
                return;
            }
            0x8014B474 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B484 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x801A0000;
                p.r[17] = p.r[17].wrapping_add(0x00003E70);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.pc = 0x8014B4B0;
            }
            0x8014B4B0 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E70));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B4D0 } else { 0x8014B4C8 };
            }
            0x8014B4C8 => {
                p.cycles += 2;
                p.r[31] = 0x8014B4D0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014C19C;
                return;
            }
            0x8014B4D0 => {
                p.cycles += 5;
                p.r[17] = p.r[17].wrapping_add(0x00000228);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000228);
                p.pc = if b_taken { 0x8014B4B0 } else { 0x8014B4E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B4E4 => {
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
            0x8014B504 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.r[30] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                let b_taken = p.r[22] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.pc = if b_taken { 0x8014B7A0 } else { 0x8014B54C };
                if b_taken { return; }
            }
            0x8014B54C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B7A0 } else { 0x8014B55C };
                if b_taken { return; }
            }
            0x8014B55C => {
                p.cycles += 2;
                p.r[31] = 0x8014B564;
                p.pc = 0x8014B8F8;
                return;
            }
            0x8014B564 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[20] << 2;
                p.pc = if b_taken { 0x8014B78C } else { 0x8014B570 };
                if b_taken { return; }
            }
            0x8014B570 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[17] = p.r32(p.r[2].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014B78C } else { 0x8014B590 };
                if b_taken { return; }
            }
            0x8014B590 => {
                p.cycles += 8;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000009C));
                                p.w32(p.r[16].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[31] = 0x8014B5B0;
                p.pc = 0x801495A8;
                return;
            }
            0x8014B5B0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8014B5BC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80149604;
                return;
            }
            0x8014B5BC => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000080);
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[31] = 0x8014B5CC;
                p.r[6] = p.r[29].wrapping_add(0x00000040);
                p.pc = 0x80154118;
                return;
            }
            0x8014B5CC => {
                p.cycles += 26;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[31] = 0x8014B634;
                p.pc = 0x80138888;
                return;
            }
            0x8014B634 => {
                p.cycles += 3;
                p.r[17] = p.r[2] & 0x3F;
                let b_taken = (p.r[17] as i32) > 0;
                p.pc = if b_taken { 0x8014B698 } else { 0x8014B640 };
            }
            0x8014B640 => {
                p.cycles += 22;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[21].wrapping_add(0x00000005);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0x0000000F);
                p.pc = 0x8014B75C;
                return;
            }
            0x8014B698 => {
                p.cycles += 20;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8014B6E8;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x8013FE04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b6e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014B6E8 => {
                p.cycles += 29;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[19].wrapping_add(0x00000005);
                p.r[2] = p.r[21].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[19] = p.r[19].wrapping_add(0x00000003);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0x0000000F);
                p.pc = 0x8014B75C;
            }
            0x8014B75C => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[31] = 0x8014B768;
                p.pc = 0x80138888;
                return;
            }
            0x8014B768 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x8014B77C;
                p.pc = 0x80138888;
                return;
            }
            0x8014B77C => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000001C), 0u32);
                p.pc = 0x8014B78C;
            }
            0x8014B78C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014B55C } else { 0x8014B7A0 };
                if b_taken { return; }
            }
            0x8014B7A0 => {
                p.cycles += 17;
                p.r[16] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000714));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[29].wrapping_add(0x00000050), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000052), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000054), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.r[31] = 0x8014B7E4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.pc = 0x8014BAD4;
                return;
            }
            0x8014B7E4 => {
                p.cycles += 15;
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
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
            0x8014B820 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[8] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[8] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.pc = if b_taken { 0x8014B8E8 } else { 0x8014B840 };
            }
            0x8014B840 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8014B898 } else { 0x8014B854 };
            }
            0x8014B854 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x8014B8C0;
            }
            0x8014B898 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x8014B8C0;
            }
            0x8014B8C0 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[4].wrapping_add(0x0000011C), p.r[8]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[11]);
                p.r[31] = 0x8014B8E8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[12]);
                p.pc = 0x8014BAD4;
                return;
            }
            0x8014B8E8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B8F8 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00003D50);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014B908;
            }
            0x8014B908 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003D68));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014B938 } else { 0x8014B920 };
            }
            0x8014B920 => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x8014B908 } else { 0x8014B934 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014B934 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014B938;
            }
            0x8014B938 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014B940 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014B95C;
            }
            0x8014B95C => {
                p.cycles += 7;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00003D50);
                p.r[16] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014BAA8 } else { 0x8014B978 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b978(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014B978 => {
                p.cycles += 31;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D5C)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D5E)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D60)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003D64));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8014B9F4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8014B9F4 => {
                p.cycles += 26;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014BA6C } else { 0x8014BA5C };
            }
            0x8014BA5C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x8014BA6C;
            }
            0x8014BA6C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014BA94 } else { 0x8014BA84 };
            }
            0x8014BA84 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8014BA90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x8014BA90 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.pc = 0x8014BA94;
            }
            0x8014BA94 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.pc = 0x8014BAA8;
            }
            0x8014BAA8 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x8014B95C } else { 0x8014BAB8 };
                if b_taken { return; }
            }
            0x8014BAB8 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014BAD4 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x8014BB24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014BEF4;
                return;
            }
            0x8014BB24 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8014BEC0 } else { 0x8014BB30 };
                if b_taken { return; }
            }
            0x8014BB30 => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x8014BB78;
                p.pc = 0x80138888;
                return;
            }
            0x8014BB78 => {
                p.cycles += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x8014BBCC;
                p.pc = 0x80138888;
                return;
            }
            0x8014BBCC => {
                p.cycles += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[31] = 0x8014BC20;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014bc20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014BC20 => {
                p.cycles += 21;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[31] = 0x8014BC74;
                p.pc = 0x80138888;
                return;
            }
            0x8014BC74 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x8014BC88;
                p.pc = 0x80138888;
                return;
            }
            0x8014BC88 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x8014BCA0;
                p.pc = 0x80138888;
                return;
            }
            0x8014BCA0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[3]);
                p.r[31] = 0x8014BCB8;
                p.pc = 0x80138888;
                return;
            }
            0x8014BCB8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[3]);
                p.r[31] = 0x8014BCD0;
                p.pc = 0x80138888;
                return;
            }
            0x8014BCD0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[3]);
                p.r[31] = 0x8014BCE8;
                p.pc = 0x80138888;
                return;
            }
            0x8014BCE8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[3]);
                p.r[31] = 0x8014BD00;
                p.pc = 0x80138888;
                return;
            }
            0x8014BD00 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[3]);
                p.r[31] = 0x8014BD18;
                p.pc = 0x80138888;
                return;
            }
            0x8014BD18 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[3]);
                p.r[31] = 0x8014BD30;
                p.pc = 0x80138888;
                return;
            }
            0x8014BD30 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[3]);
                p.pc = 0x8014BD48;
            }
            0x8014BD48 => {
                p.cycles += 7;
                p.w32(p.r[4].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8014BD48 } else { 0x8014BD64 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014BD64 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014BD8C } else { 0x8014BD6C };
            }
            0x8014BD6C => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[23]);
                p.w32(p.r[28].wrapping_add(0x0000071C), p.r[16]);
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.r[31] = 0x8014BD84;
                p.pc = 0x801514B8;
                return;
            }
            0x8014BD84 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8014BD8C;
            }
            0x8014BD8C => {
                p.cycles += 8;
                p.w16(p.r[16].wrapping_add(0x000000B8), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000BC), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B4), 0u32 as u16);
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x8014BDD8 } else { 0x8014BDAC };
            }
            0x8014BDAC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                p.pc = 0x8014BDE4;
            }
            0x8014BDD8 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000A8), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000AC), 0u32);
                p.pc = 0x8014BDE4;
            }
            0x8014BDE4 => {
                p.cycles += 2;
                let b_taken = p.r[30] == 0u32;
                p.pc = if b_taken { 0x8014BE7C } else { 0x8014BDEC };
                if b_taken { return; }
            }
            0x8014BDEC => {
                p.cycles += 2;
                p.r[31] = 0x8014BDF4;
                p.pc = 0x80138888;
                return;
            }
            0x8014BDF4 => {
                p.cycles += 3;
                p.r[3] = p.r[2] & 0x3;
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8014BE14 } else { 0x8014BE00 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014be00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014BE00 => {
                p.cycles += 2;
                p.r[31] = 0x8014BE08;
                p.pc = 0x80138888;
                return;
            }
            0x8014BE08 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.pc = 0x8014BE78;
            }
            0x8014BE14 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8014BE3C } else { 0x8014BE20 };
            }
            0x8014BE20 => {
                p.cycles += 2;
                p.r[31] = 0x8014BE28;
                p.pc = 0x80138888;
                return;
            }
            0x8014BE28 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w16(p.r[16].wrapping_add(0x000000B0), p.r[2] as u16);
                p.pc = 0x8014BE7C;
            }
            0x8014BE3C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8014BE60 } else { 0x8014BE44 };
            }
            0x8014BE44 => {
                p.cycles += 2;
                p.r[31] = 0x8014BE4C;
                p.pc = 0x80138888;
                return;
            }
            0x8014BE4C => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w16(p.r[16].wrapping_add(0x000000B4), p.r[2] as u16);
                p.pc = 0x8014BE7C;
            }
            0x8014BE60 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8014BE7C } else { 0x8014BE68 };
            }
            0x8014BE68 => {
                p.cycles += 2;
                p.r[31] = 0x8014BE70;
                p.pc = 0x80138888;
                return;
            }
            0x8014BE70 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.pc = 0x8014BE78;
            }
            0x8014BE78 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x000000B2), p.r[2] as u16);
                p.pc = 0x8014BE7C;
            }
            0x8014BE7C => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x8014BEB0 } else { 0x8014BE84 };
            }
            0x8014BE84 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C4), p.r[2] as u16);
                p.pc = 0x8014BEBC;
            }
            0x8014BEB0 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000C2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000C4), 0u32 as u16);
                p.pc = 0x8014BEBC;
            }
            0x8014BEBC => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x8014BEC0;
            }
            0x8014BEC0 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x8014BEF4 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00003E70);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014BF04;
            }
            0x8014BF04 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E70));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014BF34 } else { 0x8014BF1C };
                if b_taken { return; }
            }
            0x8014BF1C => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000228);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000228);
                p.pc = if b_taken { 0x8014BF04 } else { 0x8014BF30 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014bf30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014BF30 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014BF34;
            }
            0x8014BF34 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014BF3C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014BF60;
            }
            0x8014BF60 => {
                p.cycles += 7;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00003E70);
                p.r[17] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014C168 } else { 0x8014BF7C };
            }
            0x8014BF7C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014C030 } else { 0x8014BF94 };
            }
            0x8014BF94 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014BF98;
            }
            0x8014BF98 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000AC));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8014BF98 } else { 0x8014BFE0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014BFE0 => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C4)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000B8);
                p.r[5] = p.r[17].wrapping_add(0x000000C8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x8014C028;
                p.pc = 0x801409D4;
                return;
            }
            0x8014C028 => {
                p.cycles += 2;
                p.pc = 0x8014C154;
            }
            0x8014C030 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8014C154 } else { 0x8014C044 };
            }
            0x8014C044 => {
                p.cycles += 2;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014C04C;
            }
            0x8014C04C => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000074), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000F0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000F4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000007C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B2)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000B8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B4)) as u32;
                p.r[5] = p.r[17].wrapping_add(0x000000C8);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8014C10C;
            }
            0x8014C10C => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x8014C120;
                p.pc = 0x801409D4;
                return;
            }
            0x8014C120 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014C04C } else { 0x8014C12C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014C12C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E7C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014C154 } else { 0x8014C14C };
            }
            0x8014C14C => {
                p.cycles += 2;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                p.pc = 0x8014C154;
            }
            0x8014C154 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.pc = 0x8014C168;
            }
            0x8014C168 => {
                p.cycles += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000228);
                p.pc = if b_taken { 0x8014BF60 } else { 0x8014C178 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014C178 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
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

pub fn f_8014c19c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014C19C => {
                p.cycles += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFE60);
                p.w32(p.r[29].wrapping_add(0x0000019C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000198), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000194), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000190), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000018C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000188), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000184), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000180), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000017C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000178), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[5]);
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[11]);
                p.r[5] = p.r8(p.r[12].wrapping_add(0x00000027)) as u32;
                p.r[6] = p.r8(p.r[12].wrapping_add(0x00000026)) as u32;
                p.r[7] = p.r16(p.r[12].wrapping_add(0x00000024)) as u32;
                p.r[4] = 0x1F800000;
                p.r[4] = p.r[4] | 0x60;
                p.r[16] = p.r[12].wrapping_add(0x0000001C);
                p.r[31] = 0x8014C204;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014215C;
                return;
            }
            0x8014C204 => {
                p.cycles += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                                p.r[5] = p.r8(p.r[11].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[11].wrapping_add(0x00000024)) as u32;
                p.r[4] = 0x1F800000;
                p.r[4] = p.r[4] | 0x6C;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x8014C228;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014215C;
                return;
            }
            0x8014C228 => {
                p.cycles += 4;
                p.r[1] = 0x1F800000;
                p.w32(p.r[1].wrapping_add(0x00000088), 0u32);
                p.r[31] = 0x8014C238;
                p.pc = 0x801495F8;
                return;
            }
            0x8014C238 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[17] = p.r[29].wrapping_add(0x00000058);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000138), p.r[2]);
                p.r[31] = 0x8014C250;
                p.r[4] = p.r[12].wrapping_add(0x000000C8);
                p.pc = 0x80140984;
                return;
            }
            0x8014C250 => {
                p.cycles += 3;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000138));
                p.r[31] = 0x8014C25C;
                p.r[4] = p.r[11].wrapping_add(0x00000020);
                p.pc = 0x80140410;
                return;
            }
            0x8014C25C => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                p.r[31] = 0x8014C26C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80149970;
                return;
            }
            0x8014C26C => {
                p.cycles += 2;
                p.r[31] = 0x8014C274;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x8014C274 => {
                p.cycles += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[4] = p.r32(p.r[12].wrapping_add(0x00000004));
                p.r[31] = 0x8014C288;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.pc = 0x80140440;
                return;
            }
            0x8014C288 => {
                p.cycles += 5;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[4] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.r[31] = 0x8014C29C;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.pc = 0x80140470;
                return;
            }
            0x8014C29C => {
                p.cycles += 9;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000004));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[31] = 0x8014C2C0;
                p.w32(p.r[29].wrapping_add(0x00000110), 0u32);
                p.pc = 0x8014A1A8;
                return;
            }
            0x8014C2C0 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000070), 0u32);
                p.r[31] = 0x8014C2D4;
                p.w32(p.r[29].wrapping_add(0x00000074), 0u32);
                p.pc = 0x801404A0;
                return;
            }
            0x8014C2D4 => {
                p.cycles += 6;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.w32(p.r[29].wrapping_add(0x00000130), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000120), 0u32);
                p.pc = if b_taken { 0x8014D324 } else { 0x8014C2EC };
                if b_taken { return; }
            }
            0x8014C2EC => {
                p.cycles += 3;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[10] = p.r[29].wrapping_add(0x00000098);
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[12]);
                p.pc = 0x8014C2F8;
            }
            0x8014C2F8 => {
                p.cycles += 19;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000EC));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000F0));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000F4));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[17] = p.r[10].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.pc = 0x8014C344;
            }
            0x8014C344 => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[5] = p.r[29].wrapping_add(0x00000048);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[4] = p.r[11].wrapping_add(0x000000C8);
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x8014C398;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8014C398 => {
                p.cycles += 4;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014C344 } else { 0x8014C3A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014C3A8 => {
                p.cycles += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000160));
                                p.r[12] = p.r32(p.r[12].wrapping_add(0x000000E8));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.w32(p.r[29].wrapping_add(0x00000128), p.r[12]);
                p.r[11] = p.r32(p.r[11].wrapping_add(0x000000F8));
                                p.w32(p.r[29].wrapping_add(0x00000140), p.r[11]);
                p.r[9] = p.r32(p.r[12].wrapping_add(0x00000004));
                p.r[12] = p.r32(p.r[12].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[12]);
                p.r[19] = p.r32(p.r[11].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000010));
                                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000118), 0u32);
                p.pc = if b_taken { 0x8014D2FC } else { 0x8014C3EC };
                if b_taken { return; }
            }
            0x8014C3EC => {
                p.cycles += 7;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r32(p.r[12].wrapping_add(0x0000000C));
                                p.r[2] = if p.r[2] < p.r[11] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014D32C } else { 0x8014C408 };
                if b_taken { return; }
            }
            0x8014C408 => {
                p.cycles += 14;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[3] = p.r[3] >> 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[12].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[11].wrapping_add(0x000000F4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8014D2D4 } else { 0x8014C440 };
                if b_taken { return; }
            }
            0x8014C440 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[5] = p.r[3] & 0x7;
                p.r[2] = p.r[2] >> 6;
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[5] != p.r[2];
                p.r[17] = p.r[12].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x8014C770 } else { 0x8014C464 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

