// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011F03C {
        if v_pc >= 0x8011E000 && v_pc <= 0x8011E214 { f_8011e000(p); return; }
        if v_pc >= 0x8011E220 && v_pc <= 0x8011E3FC { f_8011e220(p); return; }
        if v_pc >= 0x8011E404 && v_pc <= 0x8011E648 { f_8011e404(p); return; }
        if v_pc >= 0x8011E654 && v_pc <= 0x8011E918 { f_8011e654(p); return; }
        if v_pc >= 0x8011E93C && v_pc <= 0x8011EC48 { f_8011e93c(p); return; }
        if v_pc >= 0x8011EC50 && v_pc <= 0x8011ED88 { f_8011ec50(p); return; }
        if v_pc >= 0x8011ED94 && v_pc <= 0x8011F034 { f_8011ed94(p); return; }
    } else {
        if v_pc >= 0x8011F03C && v_pc <= 0x8011F1E0 { f_8011f03c(p); return; }
        if v_pc >= 0x8011F1E8 && v_pc <= 0x8011F3B4 { f_8011f1e8(p); return; }
        if v_pc >= 0x8011F3D4 && v_pc <= 0x8011F6CC { f_8011f3d4(p); return; }
        if v_pc >= 0x8011F6E8 && v_pc <= 0x8011F9D8 { f_8011f6e8(p); return; }
        if v_pc >= 0x8011F9E4 && v_pc <= 0x8011FC98 { f_8011f9e4(p); return; }
        if v_pc >= 0x8011FCA0 && v_pc <= 0x8011FF98 { f_8011fca0(p); return; }
        if v_pc >= 0x8011FFB4 && v_pc <= 0x8011FFB4 { f_8011ffb4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8011e000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011E000 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011E044 } else { 0x8011E018 };
            }
            0x8011E018 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011E044 } else { 0x8011E028 };
            }
            0x8011E028 => {
                cyc += 7;
                p.r[7] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[21];
                p.r[6] = p.r[20];
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8011E044;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011E044 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E078 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FE0;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E094 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FD8;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E0B0 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FD8;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E0DC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FD8;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4], p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E0F8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FE0;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4], p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E114 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011E124;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D07C; return;
            }
            0x8011E124 => {
                cyc += 11;
                p.r[16] = p.r[2];
                p.r[2] = p.r16(p.r[16]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[31] = 0x8011E150;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FD550; return;
            }
            0x8011E150 => {
                cyc += 7;
                p.r[2] = 0x00000004;
                p.w8(p.r[16].wrapping_add(0x00000151), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E16C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[4] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8011E1B4 } else { 0x8011E180 };
            }
            0x8011E180 => {
                cyc += 2;
                p.r[6] = p.r[2];
                p.r[3] = 0x00000000;
                cur_pc = 0x8011E188;
            }
            0x8011E188 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011E1A4 } else { 0x8011E1A0 };
            }
            0x8011E1A0 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = 0x8011E1A4;
            }
            0x8011E1A4 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011E188 } else { 0x8011E1B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E1B4 => {
                cyc += 4;
                p.r[2] = p.r[5];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E1C4 => {
                cyc += 3;
                p.r[3] = 0x00000000;
                p.r[5] = 0x80160000;
                p.r[5] = 0x80162F28;
                cur_pc = 0x8011E1D0;
            }
            0x8011E1D0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[4] == p.r[2];
                cur_pc = if b_taken { 0x8011E1F0 } else { 0x8011E1E0 };
            }
            0x8011E1E0 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 14 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011E1D0 } else { 0x8011E1F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E1F0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E1F8 => {
                cyc += 7;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162F28;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E214 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005DC)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e220(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011E220 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                cur_pc = if b_taken { 0x8011E284 } else { 0x8011E24C };
            }
            0x8011E24C => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8011E250;
            }
            0x8011E250 => {
                cyc += 2;
                p.r[2] = 0x00000005;
                p.r[3] = p.r[4].wrapping_add(0x000000B4);
                cur_pc = 0x8011E258;
            }
            0x8011E258 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00007FB8), 0u32 as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFDC);
                cur_pc = if b_taken { 0x8011E258 } else { 0x8011E270 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E270 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011E250 } else { 0x8011E284 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E284 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011E2CC } else { 0x8011E294 };
            }
            0x8011E294 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8011E298;
            }
            0x8011E298 => {
                cyc += 2;
                p.r[2] = 0x00000005;
                p.r[3] = p.r[4].wrapping_add(0x000000B4);
                cur_pc = 0x8011E2A0;
            }
            0x8011E2A0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0xFFFF8EA8), 0u32 as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFDC);
                cur_pc = if b_taken { 0x8011E2A0 } else { 0x8011E2B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E2B8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011E298 } else { 0x8011E2CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E2CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011E35C } else { 0x8011E2DC };
            }
            0x8011E2DC => {
                cyc += 7;
                p.r[21] = 0x80180000;
                p.r[21] = 0x80187D44;
                p.r[20] = 0x80187B10;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80180FEC;
                p.r[18] = 0x80187D44;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011E2F8;
            }
            0x8011E2F8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007CFC));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[21].wrapping_add(0x000004A8);
                cur_pc = if b_taken { 0x8011E33C } else { 0x8011E310 };
            }
            0x8011E310 => {
                cyc += 8;
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[7].wrapping_add(0x000000B0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19]);
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.r[6] = 0x00000001;
                p.r[31] = 0x8011E330;
                p.r[7] = p.r[7].wrapping_add(0x000000C8);
                p.cycles = cyc; p.pc = 0x8014E66C; return;
            }
            0x8011E330 => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x8011E33C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E05F0; return;
            }
            0x8011E33C => {
                cyc += 8;
                p.r[20] = p.r[20].wrapping_add(0x00000814);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011E2F8 } else { 0x8011E35C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E35C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011E3EC } else { 0x8011E36C };
            }
            0x8011E36C => {
                cyc += 7;
                p.r[21] = 0x80190000;
                p.r[21] = 0x80188C34;
                p.r[20] = 0x80188B5C;
                p.r[19] = 0x80190000;
                p.r[19] = 0x80188B38;
                p.r[18] = 0x80188C34;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011E388;
            }
            0x8011E388 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90F8));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[21].wrapping_add(0x00000644);
                cur_pc = if b_taken { 0x8011E3CC } else { 0x8011E3A0 };
            }
            0x8011E3A0 => {
                cyc += 8;
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[7].wrapping_add(0x000000B0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19]);
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.r[6] = 0x00000001;
                p.r[31] = 0x8011E3C0;
                p.r[7] = p.r[7].wrapping_add(0x000000C8);
                p.cycles = cyc; p.pc = 0x8014E66C; return;
            }
            0x8011E3C0 => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x8011E3CC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E05F0; return;
            }
            0x8011E3CC => {
                cyc += 8;
                p.r[20] = p.r[20].wrapping_add(0x00000854);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011E388 } else { 0x8011E3EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E3EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011E424; return; }
                cur_pc = 0x8011E3FC;
            }
            0x8011E3FC => {
                cyc += 2;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80187B10;
                p.cycles = cyc; p.pc = 0x8011E404; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e404(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011E404 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8011E410;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E2DD0; return;
            }
            0x8011E410 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011E404 } else { 0x8011E424 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E424 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011E4C0 } else { 0x8011E434 };
            }
            0x8011E434 => {
                cyc += 3;
                p.r[18] = 0x80190000;
                p.r[18] = 0x80188B5C;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011E440;
            }
            0x8011E440 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8011E44C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E2DD0; return;
            }
            0x8011E44C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8C3A)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011E4A8 } else { 0x8011E464 };
            }
            0x8011E464 => {
                cyc += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92AC));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92B8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011E490 } else { 0x8011E48C };
            }
            0x8011E48C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011E490;
            }
            0x8011E490 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 683 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011E4A8 } else { 0x8011E49C };
            }
            0x8011E49C => {
                cyc += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B9B), p.r[2] as u8);
                cur_pc = 0x8011E4A8;
            }
            0x8011E4A8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011E440 } else { 0x8011E4C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E4C0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011E638 } else { 0x8011E4D0 };
            }
            0x8011E4D0 => {
                cyc += 3;
                p.r[18] = 0x80180000;
                p.r[18] = 0x80187B10;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011E4DC;
            }
            0x8011E4DC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007D46)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8011E504 } else { 0x8011E4F4 };
            }
            0x8011E4F4 => {
                cyc += 2;
                p.r[31] = 0x8011E4FC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E3800; return;
            }
            0x8011E4FC => {
                cyc += 2;
                p.r[4] = p.r[18];
                cur_pc = 0x8011E618;
            }
            0x8011E504 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00007D54)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011E618 } else { 0x8011E520 };
            }
            0x8011E520 => {
                cyc += 48;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF81F4)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF81F6)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0xFFFF81F8)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[9] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[10] = p.r32(p.r[1].wrapping_add(0xFFFF8214));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[11] = p.r32(p.r[1].wrapping_add(0xFFFF8224));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[12] = p.r32(p.r[1].wrapping_add(0xFFFF8228));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[13] = p.r32(p.r[1].wrapping_add(0xFFFF822C));
                p.r[5] = 0x80190000;
                p.r[5] = 0x801881EC;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[4] = p.r[5].wrapping_add(0x000000C8);
                p.r[5] = p.r[5].wrapping_add(0x00000050);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8204), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8206), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8208), p.r[7] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF829C), p.r[8]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A0), p.r[9]);
                p.r[1] = 0x80190000;
                cur_pc = 0x8011E5E0;
            }
            0x8011E5E0 => {
                cyc += 13;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A4), p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A8), p.r[11]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82AC), p.r[12]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82B0), p.r[13]);
                p.r[31] = 0x8011E614;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x8011E614 => {
                cyc += 1;
                p.r[4] = p.r[18];
                cur_pc = 0x8011E618;
            }
            0x8011E618 => {
                cyc += 2;
                p.r[31] = 0x8011E620;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E405C; return;
            }
            0x8011E620 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011E4DC } else { 0x8011E638 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E638 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011E7B0; return; }
                cur_pc = 0x8011E648;
            }
            0x8011E648 => {
                cyc += 3;
                p.r[18] = 0x80190000;
                p.r[18] = 0x80188B5C;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011E654; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e654(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011E654 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8C36)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8011E67C } else { 0x8011E66C };
            }
            0x8011E66C => {
                cyc += 2;
                p.r[31] = 0x8011E674;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E3800; return;
            }
            0x8011E674 => {
                cyc += 2;
                p.r[4] = p.r[18];
                cur_pc = 0x8011E790;
            }
            0x8011E67C => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8C44)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011E790 } else { 0x8011E698 };
            }
            0x8011E698 => {
                cyc += 48;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF9280)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF9282)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0xFFFF9284)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[9] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[10] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[11] = p.r32(p.r[1].wrapping_add(0xFFFF92B0));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[12] = p.r32(p.r[1].wrapping_add(0xFFFF92B4));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[13] = p.r32(p.r[1].wrapping_add(0xFFFF92B8));
                p.r[5] = 0x80190000;
                p.r[5] = 0x80189278;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[4] = p.r[5].wrapping_add(0x000000C8);
                p.r[5] = p.r[5].wrapping_add(0x00000050);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9290), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9292), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9294), p.r[7] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9328), p.r[8]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF932C), p.r[9]);
                p.r[1] = 0x80190000;
                cur_pc = 0x8011E758;
            }
            0x8011E758 => {
                cyc += 13;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9330), p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9334), p.r[11]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9338), p.r[12]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF933C), p.r[13]);
                p.r[31] = 0x8011E78C;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x8011E78C => {
                cyc += 1;
                p.r[4] = p.r[18];
                cur_pc = 0x8011E790;
            }
            0x8011E790 => {
                cyc += 2;
                p.r[31] = 0x8011E798;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E405C; return;
            }
            0x8011E798 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011E654 } else { 0x8011E7B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011E7B0 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011E7D8 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                if b_taken { p.cycles = cyc; p.pc = 0x8011EAE4; return; }
                cur_pc = 0x8011E810;
            }
            0x8011E810 => {
                cyc += 8;
                p.r[6] = 0x80190000;
                p.r[6] = 0x8018EF10;
                p.r[30] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[6] = 0x80180000;
                p.r[6] = 0x80187A5C;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                cur_pc = 0x8011E830;
            }
            0x8011E830 => {
                cyc += 12;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[6] << 2;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[6]);
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 7;
                cur_pc = if b_taken { 0x8011E87C } else { 0x8011E860 };
            }
            0x8011E860 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018820C;
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x8011E8A0;
            }
            0x8011E87C => {
                cyc += 9;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80189298;
                cur_pc = 0x8011E8A0;
            }
            0x8011E8A0 => {
                cyc += 5;
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011EA98; return; }
                cur_pc = 0x8011E8B4;
            }
            0x8011E8B4 => {
                cyc += 3;
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = 0x00000000;
                p.r[21] = 0x00000000;
                cur_pc = 0x8011E8C0;
            }
            0x8011E8C0 => {
                cyc += 4;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[6] == p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x8011EA80; return; }
                cur_pc = 0x8011E8D0;
            }
            0x8011E8D0 => {
                cyc += 11;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80187A5C;
                p.r[2] = p.r[19].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A20;
                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 7;
                cur_pc = if b_taken { 0x8011E918 } else { 0x8011E8FC };
            }
            0x8011E8FC => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018820C;
                p.r[2] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x8011E93C; return;
            }
            0x8011E918 => {
                cyc += 9;
                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80189298;
                p.cycles = cyc; p.pc = 0x8011E93C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e93c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011E93C => {
                cyc += 29;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = p.r32(p.r[22]);
                p.r[18] = p.r[21].wrapping_add(p.r[30]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD674), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018D674;
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[4] = p.r[30].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD678), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[5] = 0x80190000;
                p.r[5] = 0x8018E484;
                p.r[5] = p.r[21].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD67C), p.r[2]);
                p.r[31] = 0x8011E9B0;
                p.r[5] = p.r[30].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8011E9B0 => {
                cyc += 13;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r[20] << 1;
                p.r[17] = p.r[17].wrapping_add(p.r[6]);
                p.r[16] = p.r16(p.r[17]) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFE484));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFE488));
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x8011E9E4;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8011E9E4 => {
                cyc += 11;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018E100;
                p.r[4] = p.r[19].wrapping_add(p.r[3]);
                p.r[4] = p.r[23].wrapping_add(p.r[4]);
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                p.r[3] = p.r[19].wrapping_add(p.r[3]);
                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[3], p.r[2]);
                p.r[31] = 0x8011EA10;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x8011EA10 => {
                cyc += 23;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD674));
                                p.op_mult(p.r[2], p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD678));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD67C));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[7] = p.lo;
                p.r[31] = 0x8011EA6C;
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8011EA6C => {
                cyc += 5;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F0D4;
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                p.r[3] = p.r[19].wrapping_add(p.r[3]);
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x8011EA80;
            }
            0x8011EA80 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x0000000C);
                if b_taken { p.cycles = cyc; p.pc = 0x8011E8C0; return; }
                cur_pc = 0x8011EA98;
            }
            0x8011EA98 => {
                cyc += 19;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[6] = p.r[6].wrapping_add(0x0000001E);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[6] = p.r[6].wrapping_add(0x0000003C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[30] = p.r[30].wrapping_add(0x000000B4);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011E830; return; }
                cur_pc = 0x8011EAE4;
            }
            0x8011EAE4 => {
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
            0x8011EB18 => {
                cyc += 13;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018D674;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EB4C => {
                cyc += 11;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018E100;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EB78 => {
                cyc += 13;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018E484;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EBAC => {
                cyc += 13;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018EF10;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[5]) as u32;
                                p.r[2] = p.r[2] << 16;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EBE0 => {
                cyc += 11;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F0D4;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EC0C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011EC28;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011EC28 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000006;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if p.r[3] < 0x00000007 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011ECA4; return; }
                cur_pc = 0x8011EC38;
            }
            0x8011EC38 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x8011EC50; return; }
                cur_pc = 0x8011EC40;
            }
            0x8011EC40 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = 0x00001770;
                if b_taken { p.cycles = cyc; p.pc = 0x8011ECA8; return; }
                cur_pc = 0x8011EC48;
            }
            0x8011EC48 => {
                cyc += 2;
                p.r[3] = 0xFFFFE0C0;
                p.cycles = cyc; p.pc = 0x8011ECA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ec50(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011EC50 => {
                cyc += 3;
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x8011EC6C } else { 0x8011EC5C };
            }
            0x8011EC5C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = 0x00001770;
                cur_pc = if b_taken { 0x8011ECA8 } else { 0x8011EC64 };
            }
            0x8011EC64 => {
                cyc += 2;
                p.r[3] = 0xFFFFE0C0;
                cur_pc = 0x8011ECA8;
            }
            0x8011EC6C => {
                cyc += 3;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0xFFFFE0C0;
                cur_pc = if b_taken { 0x8011ECA8 } else { 0x8011EC78 };
            }
            0x8011EC78 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8011ECAC } else { 0x8011EC88 };
            }
            0x8011EC88 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[2] as i32) < -13920 { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] & p.r[3];
                cur_pc = 0x8011ECA8;
            }
            0x8011ECA4 => {
                cyc += 1;
                p.r[3] = 0x00000F00;
                cur_pc = 0x8011ECA8;
            }
            0x8011ECA8 => {
                cyc += 1;
                p.r[2] = p.r[3];
                cur_pc = 0x8011ECAC;
            }
            0x8011ECAC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011ECC4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8011ECD4;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011ECD4 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x8011ECE4 } else { 0x8011ECE0 };
            }
            0x8011ECE0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFCE0;
                cur_pc = 0x8011ECE4;
            }
            0x8011ECE4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011ECF4 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011ED10;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011ED10 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x8011ED34 } else { 0x8011ED1C };
            }
            0x8011ED1C => {
                cyc += 2;
                p.r[31] = 0x8011ED24;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011ED4C; return;
            }
            0x8011ED24 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2] << 1;
                p.r[2] = p.r[16];
                cur_pc = 0x8011ED34;
            }
            0x8011ED34 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011ED4C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8011ED7C } else { 0x8011ED5C };
            }
            0x8011ED5C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFF2);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011ED7C } else { 0x8011ED6C };
            }
            0x8011ED6C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFEF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011ED80 } else { 0x8011ED7C };
            }
            0x8011ED7C => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x8011ED80;
            }
            0x8011ED80 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011ED88 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000005F0), p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x8011EDA0 } else { 0x8011ED94 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ed94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011ED94 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x000005E8), p.r[2] as u8);
                cur_pc = 0x8011EDA4;
            }
            0x8011EDA0 => {
                cyc += 1;
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                cur_pc = 0x8011EDA4;
            }
            0x8011EDA4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EDAC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F0));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EDB8 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005C0));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EDC4 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EDD0 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000600));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x8011EEF4 } else { 0x8011EDF4 };
            }
            0x8011EDF4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005FC));
                p.r[1] = 0x80180000;
                p.w32_ram(0x61F07, p.r[2]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011EFC0 } else { 0x8011EE08 };
            }
            0x8011EE08 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011EE28 } else { 0x8011EE24 };
            }
            0x8011EE24 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                cur_pc = 0x8011EE28;
            }
            0x8011EE28 => {
                cyc += 36;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x62083];
                                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.op_mult(p.r[18], p.r[18]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[17] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x62084];
                p.r[4] = p.lo;
                p.r[17] = p.r[17].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[17], p.r[17]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x62085];
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x8011EEB8;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8011EEB8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8011EEC4;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8011EEC4 => {
                cyc += 8;
                p.r[4] = p.r[18];
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61EC7, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61EC7, 16, 0u32 as u16);
                p.r[31] = 0x8011EEE4;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8011EEE4 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61EC8, 0, p.r[2] as u16);
                cur_pc = 0x8011EFC0;
            }
            0x8011EEF4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011EF14 } else { 0x8011EF10 };
            }
            0x8011EF10 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                cur_pc = 0x8011EF14;
            }
            0x8011EF14 => {
                cyc += 43;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A4));
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187B1C;
                p.w16_ram(0x61EC7, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A8));
                p.r[1] = 0x80180000;
                p.w16_ram(0x61EC7, 16, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92AC));
                p.r[1] = 0x80180000;
                p.w16_ram(0x61EC8, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[5] = 0x00000007;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                p.r[31] = 0x8011EFC0;
                p.r[4] = 0x80187B10;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011EFC0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011EFDC => {
                cyc += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005F4), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8011F024 } else { 0x8011F00C };
            }
            0x8011F00C => {
                cyc += 2;
                p.r[31] = 0x8011F014;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            0x8011F014 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x8011F264; return;
            }
            0x8011F024 => {
                cyc += 2;
                p.r[31] = 0x8011F02C;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124B80; return;
            }
            0x8011F02C => {
                cyc += 2;
                p.r[31] = 0x8011F034;
                p.cycles = cyc; p.pc = 0x8014B3E0; return;
            }
            0x8011F034 => {
                cyc += 2;
                p.r[31] = 0x8011F03C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f03c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011F03C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011F0CC } else { 0x8011F04C };
            }
            0x8011F04C => {
                cyc += 5;
                p.r[18] = 0x80190000;
                p.r[18] = 0x801890FC;
                p.r[19] = 0x80190000;
                p.r[19] = 0x80188B38;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011F060;
            }
            0x8011F060 => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[4] = 0x80190000;
                p.r[4] = 0x80188B5C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011F080;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FFEFC; return;
            }
            0x8011F080 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000064;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF936E), p.r[2] as u8);
                p.r[31] = 0x8011F0AC;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F0AC => {
                cyc += 8;
                p.r[3] = p.r32(p.r[18]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[18], p.r[3]);
                p.r[4] = if (p.r[17] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011F060 } else { 0x8011F0CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011F0CC => {
                cyc += 2;
                p.r[31] = 0x8011F0D4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F0D4 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = if b_taken { 0x8011F0E8 } else { 0x8011F0E0 };
            }
            0x8011F0E0 => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000003);
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x8011F0E8;
            }
            0x8011F0E8 => {
                cyc += 8;
                p.r[2] = p.r[16] << 2;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000FC0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011F150 } else { 0x8011F108 };
            }
            0x8011F108 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x8011F110;
            }
            0x8011F110 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011F120 } else { 0x8011F11C };
            }
            0x8011F11C => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011F120;
            }
            0x8011F120 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000FC0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011F150 } else { 0x8011F138 };
            }
            0x8011F138 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8011F110 } else { 0x8011F148 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011F148 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0x00000001;
                cur_pc = 0x8011F150;
            }
            0x8011F150 => {
                cyc += 16;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00000FC0), p.r[2] as u8);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E7F, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E80, p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E81, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E82, p.r[2]);
                p.r[31] = 0x8011F190;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011F190 => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F230; return; }
                cur_pc = 0x8011F1A0;
            }
            0x8011F1A0 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF2E0));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011F1B8 => {
                cyc += 2;
                p.r[31] = 0x8011F1C0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011F284; return;
            }
            0x8011F1C0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011F230; return;
            }
            0x8011F1C8 => {
                cyc += 2;
                p.r[31] = 0x8011F1D0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011F510; return;
            }
            0x8011F1D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011F230; return;
            }
            0x8011F1D8 => {
                cyc += 2;
                p.r[31] = 0x8011F1E0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011F794; return;
            }
            0x8011F1E0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011F230; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f1e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011F1E8 => {
                cyc += 2;
                p.r[31] = 0x8011F1F0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011F9F8; return;
            }
            0x8011F1F0 => {
                cyc += 2;
                cur_pc = 0x8011F230;
            }
            0x8011F1F8 => {
                cyc += 2;
                p.r[31] = 0x8011F200;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011FC6C; return;
            }
            0x8011F200 => {
                cyc += 2;
                cur_pc = 0x8011F230;
            }
            0x8011F208 => {
                cyc += 2;
                p.r[31] = 0x8011F210;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011FEF4; return;
            }
            0x8011F210 => {
                cyc += 2;
                cur_pc = 0x8011F230;
            }
            0x8011F218 => {
                cyc += 2;
                p.r[31] = 0x8011F220;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80120178; return;
            }
            0x8011F220 => {
                cyc += 2;
                cur_pc = 0x8011F230;
            }
            0x8011F228 => {
                cyc += 2;
                p.r[31] = 0x8011F230;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801203EC; return;
            }
            0x8011F230 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8011F264 } else { 0x8011F240 };
            }
            0x8011F240 => {
                cyc += 2;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80188B5C;
                cur_pc = 0x8011F248;
            }
            0x8011F248 => {
                cyc += 2;
                p.r[31] = 0x8011F250;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F6518; return;
            }
            0x8011F250 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011F248 } else { 0x8011F264 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011F264 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011F284 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8011F344 } else { 0x8011F298 };
            }
            0x8011F298 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000B;
                cur_pc = if b_taken { 0x8011F2B8 } else { 0x8011F2A4 };
            }
            0x8011F2A4 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F3D4; return; }
                cur_pc = 0x8011F2B0;
            }
            0x8011F2B0 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000000B;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F468; return; }
                cur_pc = 0x8011F2B8;
            }
            0x8011F2B8 => {
                cyc += 24;
                p.r[3] = 0x0000000A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000000D;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000000C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000007;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000008;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F318;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F318 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFDF68;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F4FC; return; }
                cur_pc = 0x8011F324;
            }
            0x8011F324 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFFBF8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x8011F4F4; return;
            }
            0x8011F344 => {
                cyc += 25;
                p.r[2] = 0x00000010;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000011;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[3] = 0x00000010;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000011;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000014;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000013;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F3A8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F3A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C30;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F4FC; return; }
                cur_pc = 0x8011F3B4;
            }
            0x8011F3B4 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFE930;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x00000190;
                p.cycles = cyc; p.pc = 0x8011F4F4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f3d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011F3D4 => {
                cyc += 26;
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000022;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000001A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000019;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F43C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F43C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00001440;
                cur_pc = if b_taken { 0x8011F4FC } else { 0x8011F448 };
            }
            0x8011F448 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x000016A8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x000000C8;
                cur_pc = 0x8011F4F4;
            }
            0x8011F468 => {
                cyc += 26;
                p.r[2] = 0x0000002F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000031;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000002D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000036;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000035;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000036;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F4D0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F4D0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFA60;
                cur_pc = if b_taken { 0x8011F4FC } else { 0x8011F4DC };
            }
            0x8011F4DC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000280;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, 0u32);
                cur_pc = 0x8011F4F4;
            }
            0x8011F4F4 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x8011F4FC;
            }
            0x8011F4FC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011F510 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8011F5CC } else { 0x8011F524 };
            }
            0x8011F524 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000001B;
                cur_pc = if b_taken { 0x8011F544 } else { 0x8011F530 };
            }
            0x8011F530 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8011F65C } else { 0x8011F53C };
            }
            0x8011F53C => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000001B;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F6E8; return; }
                cur_pc = 0x8011F544;
            }
            0x8011F544 => {
                cyc += 25;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000020;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000015;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000001E;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000016;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000015;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F5A8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F5A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFCE0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F780; return; }
                cur_pc = 0x8011F5B4;
            }
            0x8011F5B4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000320;
                p.cycles = cyc; p.pc = 0x8011F774; return;
            }
            0x8011F5CC => {
                cyc += 26;
                p.r[2] = 0x0000000C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F634;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F634 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFD70;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F780; return; }
                cur_pc = 0x8011F640;
            }
            0x8011F640 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFFEE8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x8011F774; return;
            }
            0x8011F65C => {
                cyc += 25;
                p.r[2] = 0x0000001C;
                p.r[3] = 0x00000011;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000012;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000013;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000012;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F6C0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F6C0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFEB0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F780; return; }
                cur_pc = 0x8011F6CC;
            }
            0x8011F6CC => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000438;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000002D0;
                p.cycles = cyc; p.pc = 0x8011F774; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f6e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011F6E8 => {
                cyc += 26;
                p.r[2] = 0x0000000D;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F750;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F750 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFD58;
                cur_pc = if b_taken { 0x8011F780 } else { 0x8011F75C };
            }
            0x8011F75C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x000002A8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000001E0;
                cur_pc = 0x8011F774;
            }
            0x8011F774 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x8011F780;
            }
            0x8011F780 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011F794 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8011F844 } else { 0x8011F7A8 };
            }
            0x8011F7A8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x8011F7C8 } else { 0x8011F7B4 };
            }
            0x8011F7B4 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8011F8C0 } else { 0x8011F7C0 };
            }
            0x8011F7C0 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x8011F94C } else { 0x8011F7C8 };
            }
            0x8011F7C8 => {
                cyc += 24;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000006;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000005;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.r[3] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[3] as u16);
                p.r[31] = 0x8011F828;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F828 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000280;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F9E4; return; }
                cur_pc = 0x8011F834;
            }
            0x8011F834 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFEDE0;
                cur_pc = 0x8011F9CC;
            }
            0x8011F844 => {
                cyc += 24;
                p.r[2] = 0x00000035;
                p.r[3] = 0x00000032;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000036;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000035;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000031;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000033;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[3] as u16);
                p.r[31] = 0x8011F8A4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F8A4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFEB0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F9E4; return; }
                cur_pc = 0x8011F8B0;
            }
            0x8011F8B0 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00001A40;
                cur_pc = 0x8011F9CC;
            }
            0x8011F8C0 => {
                cyc += 25;
                p.r[2] = 0x0000001F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000020;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.r[3] = 0x00000014;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000021;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000000C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000012;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F924;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F924 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF510;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F9E4; return; }
                cur_pc = 0x8011F930;
            }
            0x8011F930 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFFCE0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000320;
                cur_pc = 0x8011F9D8;
            }
            0x8011F94C => {
                cyc += 26;
                p.r[2] = 0x00000029;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000045;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000003F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000042;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000044;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000031;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000043;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011F9B4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011F9B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFE48;
                if b_taken { p.cycles = cyc; p.pc = 0x8011F9E4; return; }
                cur_pc = 0x8011F9C0;
            }
            0x8011F9C0 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000D70;
                cur_pc = 0x8011F9CC;
            }
            0x8011F9CC => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000190;
                cur_pc = 0x8011F9D8;
            }
            0x8011F9D8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                p.cycles = cyc; p.pc = 0x8011F9E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f9e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011F9E4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011F9F8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8011FAB4 } else { 0x8011FA0C };
            }
            0x8011FA0C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000009;
                cur_pc = if b_taken { 0x8011FA2C } else { 0x8011FA18 };
            }
            0x8011FA18 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8011FB44 } else { 0x8011FA24 };
            }
            0x8011FA24 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000009;
                cur_pc = if b_taken { 0x8011FBC4 } else { 0x8011FA2C };
            }
            0x8011FA2C => {
                cyc += 24;
                p.r[3] = 0x0000000A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000051;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000009;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000000C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FA8C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FA8C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C50;
                cur_pc = if b_taken { 0x8011FC58 } else { 0x8011FA98 };
            }
            0x8011FA98 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00001630;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000001E0;
                cur_pc = 0x8011FC4C;
            }
            0x8011FAB4 => {
                cyc += 26;
                p.r[2] = 0x00000006;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000005;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000002B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FB1C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FB1C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF4C0;
                cur_pc = if b_taken { 0x8011FC58 } else { 0x8011FB28 };
            }
            0x8011FB28 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x000003C0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000320;
                cur_pc = 0x8011FC4C;
            }
            0x8011FB44 => {
                cyc += 25;
                p.r[2] = 0x0000000F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000010;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000017;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000016;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, 0u32 as u16);
                p.r[31] = 0x8011FBA8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FBA8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFE70;
                cur_pc = if b_taken { 0x8011FC58 } else { 0x8011FBB4 };
            }
            0x8011FBB4 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFE5C0;
                cur_pc = 0x8011FC40;
            }
            0x8011FBC4 => {
                cyc += 25;
                p.r[2] = 0x0000003B;
                p.r[3] = 0x00000036;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000037;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000003E;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000003E;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FC28;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FC28 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000280;
                cur_pc = if b_taken { 0x8011FC58 } else { 0x8011FC34 };
            }
            0x8011FC34 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x000023A0;
                cur_pc = 0x8011FC40;
            }
            0x8011FC40 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000002D0;
                cur_pc = 0x8011FC4C;
            }
            0x8011FC4C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x8011FC58;
            }
            0x8011FC58 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011FC6C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011FD30; return; }
                cur_pc = 0x8011FC80;
            }
            0x8011FC80 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000003E;
                if b_taken { p.cycles = cyc; p.pc = 0x8011FCA0; return; }
                cur_pc = 0x8011FC8C;
            }
            0x8011FC8C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x8011FDC4; return; }
                cur_pc = 0x8011FC98;
            }
            0x8011FC98 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000003E;
                p.cycles = cyc; p.pc = if b_taken { 0x8011FE54 } else { 0x8011FCA0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011fca0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011FCA0 => {
                cyc += 25;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000003D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000003F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000003E;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000003A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000039;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FD04;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FD04 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000001E0;
                cur_pc = if b_taken { 0x8011FEE0 } else { 0x8011FD10 };
            }
            0x8011FD10 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000258;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x00001FE0;
                cur_pc = 0x8011FED8;
            }
            0x8011FD30 => {
                cyc += 26;
                p.r[2] = 0x0000004F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000004E;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000051;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000050;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000004A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000004C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000004D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FD98;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FD98 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000023F0;
                cur_pc = if b_taken { 0x8011FEE0 } else { 0x8011FDA4 };
            }
            0x8011FDA4 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x000004B0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x00001F90;
                cur_pc = 0x8011FED8;
            }
            0x8011FDC4 => {
                cyc += 25;
                p.r[2] = 0x00000035;
                p.r[3] = 0x0000002B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000036;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000035;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[3] as u16);
                p.r[31] = 0x8011FE28;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FE28 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFE480;
                cur_pc = if b_taken { 0x8011FEE0 } else { 0x8011FE34 };
            }
            0x8011FE34 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000E10;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0x00001F40;
                cur_pc = 0x8011FED8;
            }
            0x8011FE54 => {
                cyc += 24;
                p.r[3] = 0x0000001F;
                p.r[2] = 0x00000005;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000022;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000020;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000047;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000024;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, 0u32);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FEB4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FEB4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF380;
                cur_pc = if b_taken { 0x8011FEE0 } else { 0x8011FEC0 };
            }
            0x8011FEC0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00001F90;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, 0u32);
                cur_pc = 0x8011FED8;
            }
            0x8011FED8 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x8011FEE0;
            }
            0x8011FEE0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011FEF4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011FFB4; return; }
                cur_pc = 0x8011FF08;
            }
            0x8011FF08 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000017;
                cur_pc = if b_taken { 0x8011FF28 } else { 0x8011FF14 };
            }
            0x8011FF14 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80120044; return; }
                cur_pc = 0x8011FF20;
            }
            0x8011FF20 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000017;
                if b_taken { p.cycles = cyc; p.pc = 0x801200CC; return; }
                cur_pc = 0x8011FF28;
            }
            0x8011FF28 => {
                cyc += 25;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000018;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000016;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000017;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000001A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x0000001D;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8011FF8C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011FF8C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF6F0;
                if b_taken { p.cycles = cyc; p.pc = 0x80120164; return; }
                cur_pc = 0x8011FF98;
            }
            0x8011FF98 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFFCE0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00001450;
                p.cycles = cyc; p.pc = 0x80120158; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ffb4(p: &mut Psx) {
    match p.pc {
            0x8011FFB4 => {
                p.cycles += 26;
                p.r[2] = 0x00000021;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000022;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000002B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000002A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000027;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000028;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000025;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000024;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8012001C;
                p.pc = 0x80138888; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

