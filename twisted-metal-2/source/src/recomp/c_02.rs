// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D2E10 {
        if v_pc >= 0x800D27F4 && v_pc <= 0x800D289C { f_800d27f4(p); return; }
        if v_pc >= 0x800D28A4 && v_pc <= 0x800D2968 { f_800d28a4(p); return; }
        if v_pc >= 0x800D2978 && v_pc <= 0x800D2A3C { f_800d2978(p); return; }
        if v_pc >= 0x800D2A44 && v_pc <= 0x800D2B00 { f_800d2a44(p); return; }
        if v_pc >= 0x800D2B08 && v_pc <= 0x800D2B9C { f_800d2b08(p); return; }
        if v_pc >= 0x800D2BA0 && v_pc <= 0x800D2C68 { f_800d2ba0(p); return; }
        if v_pc >= 0x800D2C6C && v_pc <= 0x800D2D18 { f_800d2c6c(p); return; }
        if v_pc >= 0x800D2D20 && v_pc <= 0x800D2E08 { f_800d2d20(p); return; }
    } else {
        if v_pc >= 0x800D2E10 && v_pc <= 0x800D2EA8 { f_800d2e10(p); return; }
        if v_pc >= 0x800D2EB0 && v_pc <= 0x800D2F58 { f_800d2eb0(p); return; }
        if v_pc >= 0x800D2F60 && v_pc <= 0x800D3008 { f_800d2f60(p); return; }
        if v_pc >= 0x800D3014 && v_pc <= 0x800D30C8 { f_800d3014(p); return; }
        if v_pc >= 0x800D30D0 && v_pc <= 0x800D3198 { f_800d30d0(p); return; }
        if v_pc >= 0x800D31A4 && v_pc <= 0x800D32AC { f_800d31a4(p); return; }
        if v_pc >= 0x800D32BC && v_pc <= 0x800D3540 { f_800d32bc(p); return; }
        if v_pc >= 0x800D3550 && v_pc <= 0x800D3678 { f_800d3550(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d27f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D27F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x915;
                p.pc = if b_taken { 0x800D2814 } else { 0x800D27FC };
            }
            0x800D27FC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x916;
                p.pc = if b_taken { 0x800D2CE4 } else { 0x800D2804 };
                if b_taken { return; }
            }
            0x800D2804 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2CC0 } else { 0x800D280C };
                if b_taken { return; }
            }
            0x800D280C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2814 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xBBC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xBBD;
                p.pc = if b_taken { 0x800D3028 } else { 0x800D2820 };
                if b_taken { return; }
            }
            0x800D2820 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D303C } else { 0x800D2828 };
                if b_taken { return; }
            }
            0x800D2828 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2830 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC1E;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3103 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D283C };
                if b_taken { return; }
            }
            0x800D283C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC1C;
                p.pc = if b_taken { 0x800D285C } else { 0x800D2844 };
            }
            0x800D2844 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xC1D;
                p.pc = if b_taken { 0x800D30E0 } else { 0x800D284C };
                if b_taken { return; }
            }
            0x800D284C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D30F0 } else { 0x800D2854 };
                if b_taken { return; }
            }
            0x800D2854 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D285C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC80;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3201 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3100 } else { 0x800D2868 };
                if b_taken { return; }
            }
            0x800D2868 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC1F;
                p.pc = if b_taken { 0x800D3114 } else { 0x800D2870 };
                if b_taken { return; }
            }
            0x800D2870 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2ED0 } else { 0x800D2878 };
                if b_taken { return; }
            }
            0x800D2878 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2880 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 4005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 4001 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D28D0 } else { 0x800D288C };
                if b_taken { return; }
            }
            0x800D288C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 3505 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FC8 } else { 0x800D2894 };
                if b_taken { return; }
            }
            0x800D2894 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 3503 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D28BC } else { 0x800D289C };
                if b_taken { return; }
            }
            0x800D289C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC83;
                p.pc = if b_taken { 0x800D315C } else { 0x800D28A4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d28a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D28A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xC84;
                p.pc = if b_taken { 0x800D3138 } else { 0x800D28AC };
                if b_taken { return; }
            }
            0x800D28AC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D314C } else { 0x800D28B4 };
                if b_taken { return; }
            }
            0x800D28B4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D28BC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFA0;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FB8 } else { 0x800D28C8 };
                if b_taken { return; }
            }
            0x800D28C8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D28D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 4010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 4006 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D28EC } else { 0x800D28DC };
            }
            0x800D28DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FF4 } else { 0x800D28E4 };
                if b_taken { return; }
            }
            0x800D28E4 => {
                p.cycles += 2;
                p.pc = 0x800D2FE0;
                return;
            }
            0x800D28EC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1389;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 5002 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3070 } else { 0x800D28F8 };
                if b_taken { return; }
            }
            0x800D28F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1388;
                p.pc = if b_taken { 0x800D2910 } else { 0x800D2900 };
            }
            0x800D2900 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3060 } else { 0x800D2908 };
                if b_taken { return; }
            }
            0x800D2908 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2910 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x13EC;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3084 } else { 0x800D291C };
                if b_taken { return; }
            }
            0x800D291C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2924 => {
                p.cycles += 2;
                p.r[31] = 0x800D292C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D292C => {
                p.cycles += 6;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xFFE;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800D3178;
                return;
            }
            0x800D2944 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2954 };
                if b_taken { return; }
            }
            0x800D2954 => {
                p.cycles += 2;
                p.r[31] = 0x800D295C;
                p.pc = 0x801495F8;
                return;
            }
            0x800D295C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2968;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801495A8;
                return;
            }
            0x800D2968 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800D3178;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2978(p: &mut Psx) {
    match p.pc {
            0x800D2978 => {
                p.cycles += 2;
                p.r[31] = 0x800D2980;
                p.pc = 0x8014952C;
                return;
            }
            0x800D2980 => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2990;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801495A8;
                return;
            }
            0x800D2990 => {
                p.cycles += 2;
                p.r[31] = 0x800D2998;
                p.pc = 0x800D1C18;
                return;
            }
            0x800D2998 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D29A4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80156344;
                return;
            }
            0x800D29A4 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800D3178;
                return;
            }
            0x800D29B0 => {
                p.cycles += 2;
                p.r[31] = 0x800D29B8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D29B8 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D29C4 => {
                p.cycles += 2;
                p.r[31] = 0x800D29CC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D29CC => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D29D8 => {
                p.cycles += 2;
                p.r[31] = 0x800D29E0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D29E0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x30;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D29EC => {
                p.cycles += 2;
                p.r[31] = 0x800D29F4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D29F4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x40;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D2A00 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A08;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A08 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x50;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D2A14 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A1C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A1C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x60;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D2A28 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A30;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A30 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x70;
                p.pc = 0x800D2AD0;
                return;
            }
            0x800D2A3C => {
                p.cycles += 2;
                p.r[31] = 0x800D2A44;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d2a44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2A44 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x80;
                p.pc = 0x800D2AD0;
            }
            0x800D2A50 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A58;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A58 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x90;
                p.pc = 0x800D2AD0;
            }
            0x800D2A64 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A6C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A6C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2A78;
                p.r[5] = 0u32 | 0xA0;
                p.pc = 0x8011961C;
                return;
            }
            0x800D2A78 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA0;
                p.pc = 0x800D2BB4;
                return;
            }
            0x800D2A84 => {
                p.cycles += 2;
                p.r[31] = 0x800D2A8C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2A8C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xB0;
                p.pc = 0x800D2AD0;
            }
            0x800D2A98 => {
                p.cycles += 2;
                p.r[31] = 0x800D2AA0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2AA0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xC0;
                p.pc = 0x800D2AD0;
            }
            0x800D2AAC => {
                p.cycles += 2;
                p.r[31] = 0x800D2AB4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2AB4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xD0;
                p.pc = 0x800D2AD0;
            }
            0x800D2AC0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2AC8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2AC8 => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE0;
                p.pc = 0x800D2AD0;
            }
            0x800D2AD0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2AD8;
                p.pc = 0x8011961C;
                return;
            }
            0x800D2AD8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000520), p.r[17]);
                p.pc = 0x800D3178;
                return;
            }
            0x800D2AE4 => {
                p.cycles += 2;
                p.r[31] = 0x800D2AEC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2AEC => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2AF8;
                p.r[5] = 0u32 | 0xF0;
                p.pc = 0x8011961C;
                return;
            }
            0x800D2AF8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B00 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B08;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012478C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2b08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2B08 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B10 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B18;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80114AA8;
                return;
            }
            0x800D2B18 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B20 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B28;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801149B8;
                return;
            }
            0x800D2B28 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B30 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B38;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80114AF8;
                return;
            }
            0x800D2B38 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B40 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B48;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80114A58;
                return;
            }
            0x800D2B48 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B50 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B58;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80114A08;
                return;
            }
            0x800D2B58 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B60 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D2B64;
            }
            0x800D2B64 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B6C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80114EEC;
                return;
            }
            0x800D2B6C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B74 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D2B78;
            }
            0x800D2B78 => {
                p.cycles += 2;
                p.r[31] = 0x800D2B80;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801152A8;
                return;
            }
            0x800D2B80 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B88 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000520));
                p.r[31] = 0x800D2B94;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80124C40;
                return;
            }
            0x800D2B94 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2B9C => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2ba0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2BA0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2BA8;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x801489B4;
                return;
            }
            0x800D2BA8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2BB0 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0xF9;
                p.pc = 0x800D2BB4;
            }
            0x800D2BB4 => {
                p.cycles += 2;
                p.r[31] = 0x800D2BBC;
                p.pc = 0x80109038;
                return;
            }
            0x800D2BBC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000520), p.r[17]);
                p.pc = 0x800D3178;
                return;
            }
            0x800D2BC8 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000528));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r[3] & 0xFFFF;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[31] = 0x800D2BE8;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2BE8 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D2BF8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80124F38;
                return;
            }
            0x800D2BF8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000528));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000528), p.r[2]);
                p.r[2] = 0u32 | 0x1FC;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1FD;
                p.pc = if b_taken { 0x800D2C20 } else { 0x800D2C14 };
            }
            0x800D2C14 => {
                p.cycles += 2;
                p.r[31] = 0x800D2C1C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80127398;
                return;
            }
            0x800D2C1C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1FD;
                p.pc = 0x800D2C20;
            }
            0x800D2C20 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1FE;
                p.pc = if b_taken { 0x800D2C34 } else { 0x800D2C28 };
            }
            0x800D2C28 => {
                p.cycles += 2;
                p.r[31] = 0x800D2C30;
                p.pc = 0x8012774C;
                return;
            }
            0x800D2C30 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1FE;
                p.pc = 0x800D2C34;
            }
            0x800D2C34 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1FA;
                p.pc = if b_taken { 0x800D2C4C } else { 0x800D2C3C };
            }
            0x800D2C3C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D2C48;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80127AE4;
                return;
            }
            0x800D2C48 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1FA;
                p.pc = 0x800D2C4C;
            }
            0x800D2C4C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1FB;
                p.pc = if b_taken { 0x800D2C6C } else { 0x800D2C54 };
                if b_taken { return; }
            }
            0x800D2C54 => {
                p.cycles += 2;
                p.r[31] = 0x800D2C5C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2C5C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2C68;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80117978;
                return;
            }
            0x800D2C68 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1FB;
                p.pc = 0x800D2C6C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2c6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2C6C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2C74 };
                if b_taken { return; }
            }
            0x800D2C74 => {
                p.cycles += 2;
                p.r[31] = 0x800D2C7C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2C7C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2C88;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80117978;
                return;
            }
            0x800D2C88 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2C90 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2C94;
            }
            0x800D2C94 => {
                p.cycles += 2;
                p.r[31] = 0x800D2C9C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123F78;
                return;
            }
            0x800D2C9C => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800D2CB4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125888;
                return;
            }
            0x800D2CB4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2CBC => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2CC0;
            }
            0x800D2CC0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2CC8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6F00;
                return;
            }
            0x800D2CC8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2CD0 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2CD4;
            }
            0x800D2CD4 => {
                p.cycles += 2;
                p.r[31] = 0x800D2CDC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80109038;
                return;
            }
            0x800D2CDC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2CE4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D2CF0;
                p.r[5] = 0u32 | 0x915;
                p.pc = 0x80109038;
                return;
            }
            0x800D2CF0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D2CFC;
                p.r[5] = 0u32 | 0x915;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2CFC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D04 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D2D10;
                p.r[5] = 0u32 | 0x914;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2D10 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D18 => {
                p.cycles += 2;
                p.r[31] = 0x800D2D20;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80115C08;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2d20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2D20 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D28 => {
                p.cycles += 2;
                p.r[31] = 0x800D2D30;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FAA0C;
                return;
            }
            0x800D2D30 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D38 => {
                p.cycles += 2;
                p.r[31] = 0x800D2D40;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FD00C;
                return;
            }
            0x800D2D40 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D48 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D2D9C } else { 0x800D2D5C };
            }
            0x800D2D5C => {
                p.cycles += 2;
                p.r[31] = 0x800D2D64;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800D2D64 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1A2;
                p.pc = if b_taken { 0x800D2D84 } else { 0x800D2D70 };
            }
            0x800D2D70 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x800D2D84 } else { 0x800D2D78 };
            }
            0x800D2D78 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000014), 0u32 as u8);
                p.pc = 0x800D3178;
                return;
            }
            0x800D2D84 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[6] as u16);
                p.pc = 0x800D2DE8;
            }
            0x800D2D9C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[18] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[18] != p.r[2];
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2DB4 };
                if b_taken { return; }
            }
            0x800D2DB4 => {
                p.cycles += 2;
                p.r[31] = 0x800D2DBC;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800D2DBC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[18];
                p.r[2] = 0u32 | 0x1A2;
                p.pc = if b_taken { 0x800D2DD8 } else { 0x800D2DC4 };
            }
            0x800D2DC4 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x800D2DD8 } else { 0x800D2DCC };
            }
            0x800D2DCC => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800D3178;
                return;
            }
            0x800D2DD8 => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[6] as u16);
                p.pc = 0x800D2DE8;
            }
            0x800D2DE8 => {
                p.cycles += 2;
                p.r[31] = 0x800D2DF0;
                p.pc = 0x8010AE58;
                return;
            }
            0x800D2DF0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000524), p.r[2]);
                p.r[31] = 0x800D2E08;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801248C8;
                return;
            }
            0x800D2E08 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2e10(p: &mut Psx) {
    match p.pc {
            0x800D2E10 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E18;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112870;
                return;
            }
            0x800D2E18 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E20 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E28;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801128CC;
                return;
            }
            0x800D2E28 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E30 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E38;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112950;
                return;
            }
            0x800D2E38 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E40 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E48;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112978;
                return;
            }
            0x800D2E48 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E50 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E58;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801129A0;
                return;
            }
            0x800D2E58 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E60 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E68;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801129C8;
                return;
            }
            0x800D2E68 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E70 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E78;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801129F0;
                return;
            }
            0x800D2E78 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E80 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E88;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112A4C;
                return;
            }
            0x800D2E88 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2E90 => {
                p.cycles += 2;
                p.r[31] = 0x800D2E98;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112AB0;
                return;
            }
            0x800D2E98 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2EA0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2EA8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80119420;
                return;
            }
            0x800D2EA8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d2eb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2EB0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x2AE;
                p.pc = 0x800D2F50;
            }
            0x800D2EB8 => {
                p.cycles += 2;
                p.r[31] = 0x800D2EC0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80119080;
                return;
            }
            0x800D2EC0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2EC8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x2B1;
                p.pc = 0x800D2F50;
            }
            0x800D2ED0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2ED8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2ED8 => {
                p.cycles += 2;
                p.r[31] = 0x800D2EE0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80119090;
                return;
            }
            0x800D2EE0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xC1F;
                p.pc = 0x800D2F50;
            }
            0x800D2EEC => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D2EF0;
            }
            0x800D2EF0 => {
                p.cycles += 2;
                p.r[31] = 0x800D2EF8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2EF8 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D2F04;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80119598;
                return;
            }
            0x800D2F04 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2F14 };
                if b_taken { return; }
            }
            0x800D2F14 => {
                p.cycles += 2;
                p.pc = 0x800D2EF0;
                if p.cycles >= p.next_event { return; }
            }
            0x800D2F1C => {
                p.cycles += 2;
                p.r[31] = 0x800D2F24;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011912C;
                return;
            }
            0x800D2F24 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2F2C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2AC;
                p.pc = 0x800D2F50;
            }
            0x800D2F38 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F40;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801192C4;
                return;
            }
            0x800D2F40 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2F48 => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2B3;
                p.pc = 0x800D2F50;
            }
            0x800D2F50 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F58;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2F58 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F60;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151338;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2f60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2F60 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F68;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801512F8;
                return;
            }
            0x800D2F68 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2F70 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F78;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112928;
                return;
            }
            0x800D2F78 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2F80 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F88;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D2F88 => {
                p.cycles += 2;
                p.r[31] = 0x800D2F90;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80119584;
                return;
            }
            0x800D2F90 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D2F9C;
                p.r[5] = 0u32 | 0x29D;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2F9C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2FA4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D2FB0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80112B9C;
                return;
            }
            0x800D2FB0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2FB8 => {
                p.cycles += 2;
                p.r[31] = 0x800D2FC0;
                p.r[5] = 0u32 | 0xFA0;
                p.pc = 0x80123F78;
                return;
            }
            0x800D2FC0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2FC8 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800D2FD8;
                p.r[6] = p.r[16].wrapping_add(0xFFFFF060);
                p.pc = 0x800D4448;
                return;
            }
            0x800D2FD8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2FE0 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2FE4;
            }
            0x800D2FE4 => {
                p.cycles += 2;
                p.r[31] = 0x800D2FEC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123F78;
                return;
            }
            0x800D2FEC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2FF4 => {
                p.cycles += 3;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800D3000;
                p.r[6] = p.r[16].wrapping_add(0xFFFFF05B);
                p.pc = 0x800D54C0;
                return;
            }
            0x800D3000 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D3008 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D3014;
                p.r[5] = 0u32 | 0xBBB;
                p.pc = 0x80123F78;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3014(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3014 => {
                p.cycles += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[31] = 0x800D3020;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D65FC;
                return;
            }
            0x800D3020 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D3028 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D3034;
                p.r[5] = 0u32 | 0xBBC;
                p.pc = 0x80123F78;
                return;
            }
            0x800D3034 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D303C => {
                p.cycles += 2;
                p.r[31] = 0x800D3044;
                p.r[5] = 0u32 | 0xBBD;
                p.pc = 0x80123F78;
                return;
            }
            0x800D3044 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D304C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D3058;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D5F54;
                return;
            }
            0x800D3058 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D3060 => {
                p.cycles += 2;
                p.r[31] = 0x800D3068;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801489B4;
                return;
            }
            0x800D3068 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D3070 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D307C;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x801489B4;
                return;
            }
            0x800D307C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D3084 => {
                p.cycles += 2;
                p.r[31] = 0x800D308C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x801489B4;
                return;
            }
            0x800D308C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D3178 } else { 0x800D309C };
                if b_taken { return; }
            }
            0x800D309C => {
                p.cycles += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x800D30A8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D6638;
                return;
            }
            0x800D30A8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D30B0 => {
                p.cycles += 2;
                p.r[31] = 0x800D30B8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80115188;
                return;
            }
            0x800D30B8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D30C0 => {
                p.cycles += 2;
                p.r[31] = 0x800D30C8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801151D0;
                return;
            }
            0x800D30C8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d30d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D30D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D30D8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80124BF4;
                return;
            }
            0x800D30D8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D30E0 => {
                p.cycles += 2;
                p.r[31] = 0x800D30E8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80116280;
                return;
            }
            0x800D30E8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D30F0 => {
                p.cycles += 2;
                p.r[31] = 0x800D30F8;
                p.r[5] = 0u32 | 0xC1D;
                p.pc = 0x80123F78;
                return;
            }
            0x800D30F8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D3100 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D310C;
                p.r[5] = 0u32 | 0xC80;
                p.pc = 0x80123F78;
                return;
            }
            0x800D310C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D3114 => {
                p.cycles += 2;
                p.r[31] = 0x800D311C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D6DE8;
                return;
            }
            0x800D311C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D3124 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D3130;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D6E30;
                return;
            }
            0x800D3130 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D3138 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D3144;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800D6E30;
                return;
            }
            0x800D3144 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D314C => {
                p.cycles += 2;
                p.r[31] = 0x800D3154;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800D6E30;
                return;
            }
            0x800D3154 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
            }
            0x800D315C => {
                p.cycles += 2;
                p.r[31] = 0x800D3164;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D1D64;
                return;
            }
            0x800D3164 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0xFFFFF251);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800D3178;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80128130;
                return;
            }
            0x800D3178 => {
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
            0x800D3198 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000001C), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d31a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D31A4 => {
                p.cycles += 4;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[9] = p.r8(p.r[29].wrapping_add(0x00000014)) as u32;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3234 } else { 0x800D31B4 };
            }
            0x800D31B4 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x800D3234 } else { 0x800D31BC };
            }
            0x800D31BC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D31D4 } else { 0x800D31C4 };
            }
            0x800D31C4 => {
                p.cycles += 2;
                let b_taken = p.r[8] != 0u32;
                p.pc = if b_taken { 0x800D31D4 } else { 0x800D31CC };
            }
            0x800D31CC => {
                p.cycles += 2;
                let b_taken = p.r[9] == 0u32;
                p.pc = if b_taken { 0x800D3234 } else { 0x800D31D4 };
            }
            0x800D31D4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 55 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D31E8 } else { 0x800D31E0 };
            }
            0x800D31E0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x63;
                p.pc = 0x800D323C;
            }
            0x800D31E8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFC9);
                p.pc = if b_taken { 0x800D31F8 } else { 0x800D31F0 };
            }
            0x800D31F0 => {
                p.cycles += 2;
                p.r[3] = p.r[4].wrapping_add(0x00000032);
                p.pc = 0x800D3238;
            }
            0x800D31F8 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x800D321C } else { 0x800D3204 };
            }
            0x800D3204 => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFE2);
                p.pc = 0x800D3238;
            }
            0x800D321C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFA8);
                p.r[2] = if p.r[2] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x800D3238 } else { 0x800D322C };
            }
            0x800D322C => {
                p.cycles += 2;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFF97);
                p.pc = 0x800D3238;
            }
            0x800D3234 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800D3238;
            }
            0x800D3238 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800D323C;
            }
            0x800D323C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3244 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[9] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = p.r[8].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[9].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D327C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8012854C;
                return;
            }
            0x800D327C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D328C => {
                p.cycles += 8;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D32AC;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80128740;
                return;
            }
            0x800D32AC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d32bc(p: &mut Psx) {
    match p.pc {
            0x800D32BC => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[9] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = p.r[8].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[9].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D32F4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80128494;
                return;
            }
            0x800D32F4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3304 => {
                p.cycles += 8;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3324;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80128848;
                return;
            }
            0x800D3324 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3334 => {
                p.cycles += 21;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000C8));
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[10] = p.r[6].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[9].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3388;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800D3388 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3398 => {
                p.cycles += 21;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000C8));
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[10] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r[9].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D33EC;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800D33EC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D33FC => {
                p.cycles += 22;
                p.r[10] = p.r[6].wrapping_add(0u32);
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000C8));
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[4] = p.r16(p.r[5].wrapping_add(0x00000008)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3454;
                p.r[6] = p.r[9].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800D3454 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3464 => {
                p.cycles += 7;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3480;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801289B0;
                return;
            }
            0x800D3480 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3490 => {
                p.cycles += 8;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D34B0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801289B0;
                return;
            }
            0x800D34B0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D34C0 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D34D8;
                p.pc = 0x80160428;
                return;
            }
            0x800D34D8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D34E8 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3518;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x800D3518 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3528 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3540;
                p.pc = 0x801605B4;
                return;
            }
            0x800D3540 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d3550(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3550 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3560;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015DBE8;
                return;
            }
            0x800D3560 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3570 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3580;
                p.pc = 0x8015DBE8;
                return;
            }
            0x800D3580 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3590 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E84));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D35A0 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E74));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D35B0 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E2C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D35C0 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E0C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D35D0 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D35EC } else { 0x800D35E8 };
            }
            0x800D35E8 => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800D35EC;
            }
            0x800D35EC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[5]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D3610 } else { 0x800D360C };
            }
            0x800D360C => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800D3610;
            }
            0x800D3610 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3620 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000024), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D362C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000024));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3638 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFEE);
                p.r[2] = if p.r[4] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x800D3738 } else { 0x800D3648 };
                if b_taken { return; }
            }
            0x800D3648 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFE960));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800D3660 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000039)) as u32;
                p.pc = 0x800D373C;
                return;
            }
            0x800D366C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003A)) as u32;
                p.pc = 0x800D373C;
                return;
            }
            0x800D3678 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003B)) as u32;
                p.pc = 0x800D373C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

