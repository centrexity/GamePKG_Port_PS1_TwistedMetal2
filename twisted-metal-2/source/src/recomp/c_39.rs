// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011B268 {
        if v_pc < 0x8011A874 {
            if v_pc >= 0x8011A004 && v_pc <= 0x8011A120 { f_8011a004(p); return; }
            if v_pc >= 0x8011A124 && v_pc <= 0x8011A2DC { f_8011a124(p); return; }
            if v_pc >= 0x8011A2F8 && v_pc <= 0x8011A59C { f_8011a2f8(p); return; }
            if v_pc >= 0x8011A5AC && v_pc <= 0x8011A85C { f_8011a5ac(p); return; }
        } else {
            if v_pc >= 0x8011A874 && v_pc <= 0x8011AA70 { f_8011a874(p); return; }
            if v_pc >= 0x8011AA80 && v_pc <= 0x8011ABF4 { f_8011aa80(p); return; }
            if v_pc >= 0x8011AC30 && v_pc <= 0x8011AE00 { f_8011ac30(p); return; }
            if v_pc >= 0x8011AE08 && v_pc <= 0x8011AFF4 { f_8011ae08(p); return; }
            if v_pc >= 0x8011AFFC && v_pc <= 0x8011B260 { f_8011affc(p); return; }
        }
    } else {
        if v_pc < 0x8011B768 {
            if v_pc >= 0x8011B268 && v_pc <= 0x8011B33C { f_8011b268(p); return; }
            if v_pc >= 0x8011B344 && v_pc <= 0x8011B494 { f_8011b344(p); return; }
            if v_pc >= 0x8011B4B0 && v_pc <= 0x8011B64C { f_8011b4b0(p); return; }
            if v_pc >= 0x8011B654 && v_pc <= 0x8011B760 { f_8011b654(p); return; }
        } else {
            if v_pc >= 0x8011B768 && v_pc <= 0x8011B918 { f_8011b768(p); return; }
            if v_pc >= 0x8011B92C && v_pc <= 0x8011BAF4 { f_8011b92c(p); return; }
            if v_pc >= 0x8011BB24 && v_pc <= 0x8011BCC4 { f_8011bb24(p); return; }
            if v_pc >= 0x8011BCCC && v_pc <= 0x8011BEF8 { f_8011bccc(p); return; }
            if v_pc >= 0x8011BF00 && v_pc <= 0x8011BFF0 { f_8011bf00(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8011a004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011A004 => {
                cyc += 2;
                p.r[31] = 0x8011A00C;
                p.cycles = cyc; p.pc = 0x801018F4; return;
            }
            0x8011A00C => {
                cyc += 2;
                p.r[31] = 0x8011A014;
                p.cycles = cyc; p.pc = 0x80100EDC; return;
            }
            0x8011A014 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A024 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005DC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.r[31] = 0x8011A03C;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x8011A03C => {
                cyc += 2;
                p.r[31] = 0x8011A044;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138898; return;
            }
            0x8011A044 => {
                cyc += 2;
                p.r[31] = 0x8011A04C;
                p.cycles = cyc; p.pc = 0x80124B80; return;
            }
            0x8011A04C => {
                cyc += 2;
                p.r[31] = 0x8011A054;
                p.cycles = cyc; p.pc = 0x8014B3E0; return;
            }
            0x8011A054 => {
                cyc += 2;
                p.r[31] = 0x8011A05C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011A05C => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x8011A084 } else { 0x8011A068 };
            }
            0x8011A068 => {
                cyc += 5;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x622E3];
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011A084 } else { 0x8011A07C };
            }
            0x8011A07C => {
                cyc += 2;
                p.r[31] = 0x8011A084;
                p.cycles = cyc; p.pc = 0x800F6080; return;
            }
            0x8011A084 => {
                cyc += 2;
                p.r[31] = 0x8011A08C;
                p.cycles = cyc; p.pc = 0x8011A198; return;
            }
            0x8011A08C => {
                cyc += 2;
                p.r[31] = 0x8011A094;
                p.cycles = cyc; p.pc = 0x80108CF0; return;
            }
            0x8011A094 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8011A0A0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8011A0A0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8011A0AC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8011A0AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A188; return; }
                cur_pc = 0x8011A0BC;
            }
            0x8011A0BC => {
                cyc += 7;
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x8011A0D8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011A0D8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011A0F0 } else { 0x8011A0EC };
            }
            0x8011A0EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011A0EC); return;
            }
            0x8011A0F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011A108 } else { 0x8011A0FC };
            }
            0x8011A0FC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8011A108 } else { 0x8011A104 };
            }
            0x8011A104 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011A104); return;
            }
            0x8011A108 => {
                cyc += 6;
                p.r[3] = p.hi;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187B10;
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[3]);
                p.r[31] = 0x8011A120;
                p.r[5] = 0x00000007;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011A120 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011A124; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a124(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011A124 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000FC0), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011A124 } else { 0x8011A140 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011A140 => {
                cyc += 2;
                p.r[31] = 0x8011A148;
                p.cycles = cyc; p.pc = 0x8011EFDC; return;
            }
            0x8011A148 => {
                cyc += 2;
                p.r[31] = 0x8011A150;
                p.cycles = cyc; p.pc = 0x8011EDD0; return;
            }
            0x8011A150 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8011A188 } else { 0x8011A160 };
            }
            0x8011A160 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                p.r[4] = 0x00000000;
                cur_pc = 0x8011A168;
            }
            0x8011A168 => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[5] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011A168 } else { 0x8011A188 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011A188 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A198 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x8011A22C } else { 0x8011A1B8 };
            }
            0x8011A1B8 => {
                cyc += 3;
                p.r[18] = 0x80180000;
                p.r[18] = 0x80187B10;
                p.r[17] = 0x00000000;
                cur_pc = 0x8011A1C4;
            }
            0x8011A1C4 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011A1E4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FD550; return;
            }
            0x8011A1E4 => {
                cyc += 3;
                p.r[4] = p.r[16] << 16;
                p.r[31] = 0x8011A1F0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CBB0; return;
            }
            0x8011A1F0 => {
                cyc += 2;
                p.r[31] = 0x8011A1F8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011A1F8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011A214 } else { 0x8011A200 };
            }
            0x8011A200 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007C20));
                p.r[31] = 0x8011A214;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011A214 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011A1C4 } else { 0x8011A22C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011A22C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A248 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8011A258;
                p.cycles = cyc; p.pc = 0x80115C84; return;
            }
            0x8011A258 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A268 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000640), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A274 => {
                cyc += 10;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00007B12), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A29C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[6] = p.r[5];
                p.r[5] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011A314; return; }
                cur_pc = 0x8011A2B4;
            }
            0x8011A2B4 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80181004;
                p.r[2] = p.r[4] << 2;
                p.r[8] = p.r[2].wrapping_add(p.r[3]);
                p.r[7] = 0x80180000;
                p.r[7] = 0x80187A98;
                cur_pc = 0x8011A2CC;
            }
            0x8011A2CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[7]);
                                let b_taken = p.r[2] != p.r[6];
                p.r[3] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A300; return; }
                cur_pc = 0x8011A2DC;
            }
            0x8011A2DC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A20;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[8], p.r[6]);
                p.r[2] = p.r32(p.r[2]);
                p.r[31] = 0x8011A2F8;
                p.cycles = cyc; p.pc = 0x8011A3FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a2f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011A2F8 => {
                cyc += 2;
                cur_pc = 0x8011A314;
            }
            0x8011A300 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8011A2CC; return; }
                cur_pc = 0x8011A314;
            }
            0x8011A314 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A324 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181004;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A340 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] & 0xFF;
                p.r[3] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00007D04), p.r[3]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x8011A380 } else { 0x8011A378 };
            }
            0x8011A378 => {
                cyc += 2;
                p.r[31] = 0x8011A380;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011A3A0; return;
            }
            0x8011A380 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A390 => {
                cyc += 4;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x622D7] & 0xFF;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A3A0 => {
                cyc += 1;
                p.r[2] = 0x000042A0;
                cur_pc = 0x8011A3A4;
            }
            0x8011A3A4 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5C), p.r[4] as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7AC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011A3A4 } else { 0x8011A3BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011A3BC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A3C4 => {
                cyc += 11;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] & 0xFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF82D8), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A3F0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x000005E0), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A3FC => {
                cyc += 47;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = p.r[16] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[2] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187B10;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[18];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187AD4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5] << 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[7] = p.r32(p.r[20]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FEC;
                p.r[3] = p.r[16] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2], p.r[7]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FF4;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2], p.r[5]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A5C;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2], p.r[16]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181004;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B14), p.r[5] as u16);
                p.w32(p.r[3], p.r[6]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B10), p.r[16] as u16);
                p.r[31] = 0x8011A4B8;
                p.cycles = cyc; p.pc = 0x800E7ED4; return;
            }
            0x8011A4B8 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A98;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[5] = p.r32(p.r[2]);
                p.r[31] = 0x8011A4DC;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FD550; return;
            }
            0x8011A4DC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8011A4F4 } else { 0x8011A4EC };
            }
            0x8011A4EC => {
                cyc += 2;
                p.r[31] = 0x8011A4F4;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011A4F4 => {
                cyc += 13;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A20;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2], 0u32);
                p.r[3] = p.r32(p.r[20]);
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B10), p.r[16] as u16);
                p.r[4] = p.r32(p.r[20]);
                p.r[31] = 0x8011A528;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8011A528 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A54C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011A56C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011D8F4; return;
            }
            0x8011A56C => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A5B4; return; }
                cur_pc = 0x8011A578;
            }
            0x8011A578 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8011A59C } else { 0x8011A594 };
            }
            0x8011A594 => {
                cyc += 2;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011A5AC; return;
            }
            0x8011A59C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[6] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000648), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011A5AC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a5ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011A5AC => {
                cyc += 2;
                p.r[31] = 0x8011A5B4;
                p.cycles = cyc; p.pc = 0x8011A5CC; return;
            }
            0x8011A5B4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A5CC => {
                cyc += 42;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[17] << 5;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x80190000;
                p.r[20] = 0x80188B5C;
                p.r[20] = p.r[16].wrapping_add(p.r[20]);
                p.r[4] = p.r[20];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x80180000;
                p.r[19] = 0x80187AD4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5] << 2;
                p.r[19] = p.r[18].wrapping_add(p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[6] = p.r32(p.r[19]);
                p.r[2] = 0x80190000;
                p.r[2] = 0x80188B38;
                p.r[3] = p.r[17] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2], p.r[6]);
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018D650;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A5C;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[3], p.r[5]);
                p.w32(p.r[2], p.r[17]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B62), p.r[5] as u16);
                p.r[31] = 0x8011A674;
                p.cycles = cyc; p.pc = 0x800EC98C; return;
            }
            0x8011A674 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A98;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B60), p.r[17] as u16);
                p.r[5] = p.r32(p.r[2]);
                p.r[4] = p.r[20];
                p.r[31] = 0x8011A69C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FFEFC; return;
            }
            0x8011A69C => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A20;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B60), p.r[17] as u16);
                p.w32(p.r[18], p.r[2]);
                p.r[2] = p.r32(p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0x00000032);
                p.w32(p.r[2].wrapping_add(0x00000118), p.r[17]);
                p.r[4] = p.r32(p.r[19]);
                p.r[31] = 0x8011A6D4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8011A6D4 => {
                cyc += 2;
                p.r[31] = 0x8011A6DC;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800D3C7C; return;
            }
            0x8011A6DC => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011A700 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF50);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[18]);
                p.r[18] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[17]);
                p.r[31] = 0x8011A734;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[16]);
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011A734 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011A760 } else { 0x8011A740 };
            }
            0x8011A740 => {
                cyc += 2;
                p.r[31] = 0x8011A748;
                p.cycles = cyc; p.pc = 0x80117B40; return;
            }
            0x8011A748 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011A760 } else { 0x8011A758 };
            }
            0x8011A758 => {
                cyc += 2;
                p.r[31] = 0x8011A760;
                p.cycles = cyc; p.pc = 0x80128138; return;
            }
            0x8011A760 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011AA70; return; }
                cur_pc = 0x8011A770;
            }
            0x8011A770 => {
                cyc += 5;
                p.r[20] = 0x80180000;
                p.r[20] = 0x80187B10;
                p.r[21] = 0x8018820C;
                p.r[19] = 0x00000000;
                p.r[16] = 0x80187B10;
                cur_pc = 0x8011A784;
            }
            0x8011A784 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FEC;
                p.r[3] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011AA70; return; }
                cur_pc = 0x8011A7A4;
            }
            0x8011A7A4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[3]);
                p.r[31] = 0x8011A7B0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011C400; return;
            }
            0x8011A7B0 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A878; return; }
                cur_pc = 0x8011A7B8;
            }
            0x8011A7B8 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61F40];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A878; return; }
                cur_pc = 0x8011A7CC;
            }
            0x8011A7CC => {
                cyc += 16;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x62083];
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000F10));
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x62084];
                p.r[8] = p.r32(p.r[20].wrapping_add(0x00000F14));
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x62085];
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000F18));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000704));
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[4] = p.r[4].wrapping_sub(p.r[8]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011A810 } else { 0x8011A80C };
            }
            0x8011A80C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011A810;
            }
            0x8011A810 => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011A85C } else { 0x8011A828 };
            }
            0x8011A828 => {
                cyc += 2;
                p.r[31] = 0x8011A830;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011A830 => {
                cyc += 11;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011A878; return; }
                cur_pc = 0x8011A85C;
            }
            0x8011A85C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61EE8];
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000F24));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011A874;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FC928; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a874(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011A874 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8011A878;
            }
            0x8011A878 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                cur_pc = if b_taken { 0x8011A93C } else { 0x8011A880 };
            }
            0x8011A880 => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x62145];
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011A93C } else { 0x8011A894 };
            }
            0x8011A894 => {
                cyc += 16;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x62288];
                p.r[6] = p.r32(p.r[21]);
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x62289];
                p.r[7] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x6228A];
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[21].wrapping_add(0x0000081C));
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011A8D8 } else { 0x8011A8D4 };
            }
            0x8011A8D4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011A8D8;
            }
            0x8011A8D8 => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011A924 } else { 0x8011A8F0 };
            }
            0x8011A8F0 => {
                cyc += 2;
                p.r[31] = 0x8011A8F8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011A8F8 => {
                cyc += 11;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011A93C } else { 0x8011A924 };
            }
            0x8011A924 => {
                cyc += 6;
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x620ED];
                p.r[6] = p.r32(p.r[21].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011A93C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FC928; return;
            }
            0x8011A93C => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FF4;
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[5] = p.r[16];
                p.r[31] = 0x8011A95C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011DB74; return;
            }
            0x8011A95C => {
                cyc += 2;
                p.r[31] = 0x8011A964;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011B89C; return;
            }
            0x8011A964 => {
                cyc += 3;
                p.r[4] = p.r[17] << 16;
                p.r[31] = 0x8011A970;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CBD0; return;
            }
            0x8011A970 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D4));
                                let b_taken = p.r[2] == p.r[17];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8011A990 } else { 0x8011A980 };
            }
            0x8011A980 => {
                cyc += 2;
                p.r[31] = 0x8011A988;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011A988 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8011A998 } else { 0x8011A990 };
            }
            0x8011A990 => {
                cyc += 2;
                p.r[31] = 0x8011A998;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80102BE8; return;
            }
            0x8011A998 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011AA20 } else { 0x8011A9A8 };
            }
            0x8011A9A8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000600));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011A9D4 } else { 0x8011A9B8 };
            }
            0x8011A9B8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61EC9];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x61ECA];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                cur_pc = 0x8011AA48;
            }
            0x8011A9D4 => {
                cyc += 19;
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
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x8011AA48;
            }
            0x8011AA20 => {
                cyc += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x8011AA48;
            }
            0x8011AA48 => {
                cyc += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[17];
                p.r[31] = 0x8011AA58;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.cycles = cyc; p.pc = 0x801563BC; return;
            }
            0x8011AA58 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[19] = p.r[19].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                if b_taken { p.cycles = cyc; p.pc = 0x8011A784; return; }
                cur_pc = 0x8011AA70;
            }
            0x8011AA70 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = if b_taken { 0x8011ABF4 } else { 0x8011AA80 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011aa80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011AA80 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x000001BC)) as u32;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x000001BA)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x000001BC), p.r[2] as u16);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8011AAF0 } else { 0x8011AA98 };
            }
            0x8011AA98 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000006;
                cur_pc = if b_taken { 0x8011AAE4 } else { 0x8011AAAC };
            }
            0x8011AAAC => {
                cyc += 4;
                p.r[5] = 0x00000024;
                p.r[6] = 0x00000096;
                p.r[31] = 0x8011AABC;
                p.r[7] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x8011AABC => {
                cyc += 6;
                p.r[4] = 0x00000006;
                p.r[5] = 0x000000A0;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180B94;
                p.r[31] = 0x8011AAD4;
                p.r[6] = 0x00000028;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8011AAD4 => {
                cyc += 2;
                p.r[31] = 0x8011AADC;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8011AADC => {
                cyc += 2;
                cur_pc = 0x8011AB0C;
            }
            0x8011AAE4 => {
                cyc += 3;
                p.w16(p.r[28].wrapping_add(0x000001BA), 0u32 as u16);
                cur_pc = 0x8011AB08;
            }
            0x8011AAF0 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011AB0C } else { 0x8011AB04 };
            }
            0x8011AB04 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x000001BA), p.r[2] as u16);
                cur_pc = 0x8011AB08;
            }
            0x8011AB08 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x000001BC), 0u32 as u16);
                cur_pc = 0x8011AB0C;
            }
            0x8011AB0C => {
                cyc += 2;
                p.r[31] = 0x8011AB14;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011AB14 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005F8), p.r[3]);
                p.r[31] = 0x8011AB30;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011AB30 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005FC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005FC), p.r[3]);
                p.r[3] = if (p.r[3] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011AB68 } else { 0x8011AB50 };
            }
            0x8011AB50 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.r[31] = 0x8011AB60;
                p.cycles = cyc; p.pc = 0x8011EFDC; return;
            }
            0x8011AB60 => {
                cyc += 2;
                cur_pc = 0x8011AB7C;
            }
            0x8011AB68 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F8));
                                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011AB84 } else { 0x8011AB7C };
            }
            0x8011AB7C => {
                cyc += 2;
                p.r[31] = 0x8011AB84;
                p.cycles = cyc; p.pc = 0x8011EDD0; return;
            }
            0x8011AB84 => {
                cyc += 16;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[3] = p.r[2] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF938A)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 13 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x8011ABD0 } else { 0x8011ABC4 };
            }
            0x8011ABC4 => {
                cyc += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0xFFFF938A), p.r[2] as u16);
                cur_pc = 0x8011ABD0;
            }
            0x8011ABD0 => {
                cyc += 2;
                p.r[31] = 0x8011ABD8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x8011ABD8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B138; return; }
                cur_pc = 0x8011ABE4;
            }
            0x8011ABE4 => {
                cyc += 2;
                p.r[31] = 0x8011ABEC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            0x8011ABEC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B138; return;
            }
            0x8011ABF4 => {
                cyc += 15;
                p.r[13] = 0x00000000;
                p.r[30] = 0xFFFFFFFF;
                p.r[12] = 0xFFFFFFFF;
                p.r[15] = 0xFFFFFFFF;
                p.r[11] = 0x00000000;
                p.r[23] = 0xFFFFFFFF;
                p.r[10] = 0x00000064;
                p.r[21] = 0xFFFFFFFF;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[20] = 0x00007D00;
                p.r[9] = 0x00000000;
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[15]);
                p.cycles = cyc; p.pc = if b_taken { 0x8011AF04 } else { 0x8011AC30 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ac30(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011AC30 => {
                cyc += 5;
                p.r[14] = 0x80190000;
                p.r[14] = 0x80188B5C;
                p.r[19] = 0x80188B66;
                p.r[16] = 0x00000000;
                p.r[8] = 0x80188B5C;
                cur_pc = 0x8011AC44;
            }
            0x8011AC44 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011AEE8; return; }
                cur_pc = 0x8011AC5C;
            }
            0x8011AC5C => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[13] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011AC80 } else { 0x8011AC78 };
            }
            0x8011AC78 => {
                cyc += 2;
                p.r[13] = p.r[3];
                p.r[22] = p.r[17];
                cur_pc = 0x8011AC80;
            }
            0x8011AC80 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0xFFFF90DC)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[11] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011ACA4 } else { 0x8011AC9C };
            }
            0x8011AC9C => {
                cyc += 2;
                p.r[11] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[17]);
                cur_pc = 0x8011ACA4;
            }
            0x8011ACA4 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8011ACC4 } else { 0x8011ACBC };
            }
            0x8011ACBC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011ACF0 } else { 0x8011ACC4 };
            }
            0x8011ACC4 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B6C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 241 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[10] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011ACF0 } else { 0x8011ACE0 };
            }
            0x8011ACE0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011ACF0 } else { 0x8011ACE8 };
            }
            0x8011ACE8 => {
                cyc += 2;
                p.r[10] = p.r[4];
                p.r[23] = p.r[17];
                cur_pc = 0x8011ACF0;
            }
            0x8011ACF0 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[5] as i32) < 4800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011AD10 } else { 0x8011AD0C };
            }
            0x8011AD0C => {
                cyc += 1;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                cur_pc = 0x8011AD10;
            }
            0x8011AD10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011AD20 } else { 0x8011AD18 };
            }
            0x8011AD18 => {
                cyc += 2;
                p.r[12] = p.r[5];
                p.r[30] = p.r[17];
                cur_pc = 0x8011AD20;
            }
            0x8011AD20 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011ADA4 } else { 0x8011AD38 };
            }
            0x8011AD38 => {
                cyc += 8;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[11]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[13]);
                p.r[31] = 0x8011AD58;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[14]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011AD58 => {
                cyc += 19;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF8B6A)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6A), p.r[3] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[13] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[2] = if (p.r[5] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = 0x8011ADB4;
            }
            0x8011ADA4 => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011AE00 } else { 0x8011ADB0 };
            }
            0x8011ADB0 => {
                cyc += 1;
                p.r[2] = if (p.r[5] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = 0x8011ADB4;
            }
            0x8011ADB4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011AE18; return; }
                cur_pc = 0x8011ADBC;
            }
            0x8011ADBC => {
                cyc += 14;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B6E)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0xFFFF8B6C)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011AE18; return; }
                cur_pc = 0x8011ADF4;
            }
            0x8011ADF4 => {
                cyc += 3;
                p.r[20] = p.r[5];
                p.r[21] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011AE18; return;
            }
            0x8011AE00 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8011AE18 } else { 0x8011AE08 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ae08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011AE08 => {
                cyc += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[15] = p.r[15].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[15]);
                cur_pc = 0x8011AE18;
            }
            0x8011AE18 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[4] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.w16(p.r[19], 0u32 as u16);
                cur_pc = if b_taken { 0x8011AEA8 } else { 0x8011AE28 };
            }
            0x8011AE28 => {
                cyc += 3;
                p.r[6] = p.r[16];
                p.r[7] = p.r[8];
                p.r[5] = 0x00000000;
                cur_pc = 0x8011AE34;
            }
            0x8011AE34 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[4];
                cur_pc = if b_taken { 0x8011AE94 } else { 0x8011AE3C };
            }
            0x8011AE3C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011AE94 } else { 0x8011AE54 };
            }
            0x8011AE54 => {
                cyc += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011AE94 } else { 0x8011AE7C };
            }
            0x8011AE7C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B66)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[7].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x8011AE94;
            }
            0x8011AE94 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011AE34 } else { 0x8011AEA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011AEA8 => {
                cyc += 5;
                p.r[2] = (p.r16(p.r[19]) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16].wrapping_add(p.r[14]);
                cur_pc = if b_taken { 0x8011AED0 } else { 0x8011AEBC };
            }
            0x8011AEBC => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                cur_pc = 0x8011AEEC;
            }
            0x8011AED0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x8011AEE8;
            }
            0x8011AEE8 => {
                cyc += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                cur_pc = 0x8011AEEC;
            }
            0x8011AEEC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000854);
                if b_taken { p.cycles = cyc; p.pc = 0x8011AC44; return; }
                cur_pc = 0x8011AF04;
            }
            0x8011AF04 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) < 0;
                p.r[2] = p.r[22] << 5;
                cur_pc = if b_taken { 0x8011AF30 } else { 0x8011AF0C };
            }
            0x8011AF0C => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                cur_pc = 0x8011AF30;
            }
            0x8011AF30 => {
                cyc += 5;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[15] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[9] as i32) < 4 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011AF4C } else { 0x8011AF44 };
            }
            0x8011AF44 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011AFEC } else { 0x8011AF4C };
            }
            0x8011AF4C => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) < 0;
                p.r[2] = p.r[23] << 5;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B0C4; return; }
                cur_pc = 0x8011AF54;
            }
            0x8011AF54 => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF90E0)) as u32;
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6A), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                p.r[31] = 0x8011AFA8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011AFA8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8011AFD8 } else { 0x8011AFB4 };
            }
            0x8011AFB4 => {
                cyc += 9;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF90E2)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                cur_pc = 0x8011AFD8;
            }
            0x8011AFD8 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x8011B0C4; return;
            }
            0x8011AFEC => {
                cyc += 2;
                let b_taken = (p.r[9] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B0C4; return; }
                cur_pc = 0x8011AFF4;
            }
            0x8011AFF4 => {
                cyc += 2;
                let b_taken = (p.r[30] as i32) < 0;
                p.r[2] = p.r[30] << 5;
                p.cycles = cyc; p.pc = if b_taken { 0x8011B030 } else { 0x8011AFFC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011affc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011AFFC => {
                cyc += 12;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011B030 } else { 0x8011B02C };
            }
            0x8011B02C => {
                cyc += 1;
                p.r[21] = 0xFFFFFFFF;
                cur_pc = 0x8011B030;
            }
            0x8011B030 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) < 0;
                p.r[2] = p.r[21] << 5;
                cur_pc = if b_taken { 0x8011B0C4 } else { 0x8011B038 };
            }
            0x8011B038 => {
                cyc += 35;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF90E6)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[4], p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.r[3] = 0x00000258;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                p.r[15] = p.hi;
                p.r[3] = ((p.r[15] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF90E4), p.r[3] as u16);
                cur_pc = 0x8011B0C4;
            }
            0x8011B0C4 => {
                cyc += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[15] as i32) > 0;
                cur_pc = if b_taken { 0x8011B138 } else { 0x8011B0D4 };
            }
            0x8011B0D4 => {
                cyc += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[15] as i32) < 0;
                p.r[2] = p.r[15] << 5;
                cur_pc = if b_taken { 0x8011B138 } else { 0x8011B0E4 };
            }
            0x8011B0E4 => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[3] as u8);
                p.r[3] = 0x00000E10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                p.r[3] = 0x00000064;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF90E4), p.r[3] as u16);
                cur_pc = 0x8011B138;
            }
            0x8011B138 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B5A4; return; }
                cur_pc = 0x8011B148;
            }
            0x8011B148 => {
                cyc += 8;
                p.r[21] = 0x80190000;
                p.r[21] = 0x8018820C;
                p.r[22] = 0x80188A20;
                p.r[23] = 0x80190000;
                p.r[23] = 0x80188B5C;
                p.r[20] = 0x801892A0;
                p.r[16] = 0x00000000;
                p.r[19] = 0x80188B5C;
                cur_pc = 0x8011B168;
            }
            0x8011B168 => {
                cyc += 2;
                p.r[31] = 0x8011B170;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011B7D8; return;
            }
            0x8011B170 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011B1B8 } else { 0x8011B17C };
            }
            0x8011B17C => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B38;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF90F8), p.r[2]);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x8011B1A4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011C4A0; return;
            }
            0x8011B1A4 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                cur_pc = 0x8011B1D8;
            }
            0x8011B1B8 => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF90F8), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x8011B1D8;
            }
            0x8011B1D8 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B90)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B200 } else { 0x8011B1F0 };
            }
            0x8011B1F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F0));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000070;
                cur_pc = if b_taken { 0x8011B228 } else { 0x8011B200 };
            }
            0x8011B200 => {
                cyc += 8;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018D650;
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[5] = p.r[16].wrapping_add(p.r[23]);
                p.r[31] = 0x8011B220;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011DB74; return;
            }
            0x8011B220 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3C8; return;
            }
            0x8011B228 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B364; return; }
                cur_pc = 0x8011B240;
            }
            0x8011B240 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000030;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B2B4; return; }
                cur_pc = 0x8011B248;
            }
            0x8011B248 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 49 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B344; return; }
                cur_pc = 0x8011B250;
            }
            0x8011B250 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B27C; return; }
                cur_pc = 0x8011B258;
            }
            0x8011B258 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 17 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B334; return; }
                cur_pc = 0x8011B260;
            }
            0x8011B260 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = if b_taken { 0x8011B3A4 } else { 0x8011B268 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b268(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B268 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8011B33C } else { 0x8011B274 };
            }
            0x8011B274 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B27C => {
                cyc += 3;
                p.r[2] = 0x00000050;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 81 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B354; return; }
                cur_pc = 0x8011B288;
            }
            0x8011B288 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x8011B2A0 } else { 0x8011B290 };
            }
            0x8011B290 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B34C; return; }
                cur_pc = 0x8011B298;
            }
            0x8011B298 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B2A0 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B35C; return; }
                cur_pc = 0x8011B2AC;
            }
            0x8011B2AC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B2B4 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 177 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B384; return; }
                cur_pc = 0x8011B2C0;
            }
            0x8011B2C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x8011B2FC } else { 0x8011B2C8 };
            }
            0x8011B2C8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 145 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B374; return; }
                cur_pc = 0x8011B2D0;
            }
            0x8011B2D0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000080;
                cur_pc = if b_taken { 0x8011B2E8 } else { 0x8011B2D8 };
            }
            0x8011B2D8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B36C; return; }
                cur_pc = 0x8011B2E0;
            }
            0x8011B2E0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B2E8 => {
                cyc += 3;
                p.r[2] = 0x000000A0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B37C; return; }
                cur_pc = 0x8011B2F4;
            }
            0x8011B2F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B2FC => {
                cyc += 3;
                p.r[2] = 0x000000D0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 209 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011B394; return; }
                cur_pc = 0x8011B308;
            }
            0x8011B308 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C0;
                cur_pc = if b_taken { 0x8011B320 } else { 0x8011B310 };
            }
            0x8011B310 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B38C; return; }
                cur_pc = 0x8011B318;
            }
            0x8011B318 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B320 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B39C; return; }
                cur_pc = 0x8011B32C;
            }
            0x8011B32C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011B3A4; return;
            }
            0x8011B334 => {
                cyc += 2;
                p.r[18] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x8011B3A0; return;
            }
            0x8011B33C => {
                cyc += 2;
                p.r[18] = 0x00000024;
                p.cycles = cyc; p.pc = 0x8011B3A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b344(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B344 => {
                cyc += 2;
                p.r[18] = 0x00000026;
                cur_pc = 0x8011B3A0;
            }
            0x8011B34C => {
                cyc += 2;
                p.r[18] = 0x00000028;
                cur_pc = 0x8011B3A0;
            }
            0x8011B354 => {
                cyc += 2;
                p.r[18] = 0x0000002A;
                cur_pc = 0x8011B3A0;
            }
            0x8011B35C => {
                cyc += 2;
                p.r[18] = 0x0000002C;
                cur_pc = 0x8011B3A0;
            }
            0x8011B364 => {
                cyc += 2;
                p.r[18] = 0x0000002E;
                cur_pc = 0x8011B3A0;
            }
            0x8011B36C => {
                cyc += 2;
                p.r[18] = 0x00000030;
                cur_pc = 0x8011B3A0;
            }
            0x8011B374 => {
                cyc += 2;
                p.r[18] = 0x00000032;
                cur_pc = 0x8011B3A0;
            }
            0x8011B37C => {
                cyc += 2;
                p.r[18] = 0x00000034;
                cur_pc = 0x8011B3A0;
            }
            0x8011B384 => {
                cyc += 2;
                p.r[18] = 0x00000036;
                cur_pc = 0x8011B3A0;
            }
            0x8011B38C => {
                cyc += 2;
                p.r[18] = 0x00000038;
                cur_pc = 0x8011B3A0;
            }
            0x8011B394 => {
                cyc += 2;
                p.r[18] = 0x0000003A;
                cur_pc = 0x8011B3A0;
            }
            0x8011B39C => {
                cyc += 1;
                p.r[18] = 0x00000041;
                cur_pc = 0x8011B3A0;
            }
            0x8011B3A0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8011B3A4;
            }
            0x8011B3A4 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                cur_pc = if b_taken { 0x8011B3C8 } else { 0x8011B3AC };
            }
            0x8011B3AC => {
                cyc += 2;
                p.r[31] = 0x8011B3B4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D3638; return;
            }
            0x8011B3B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B3C8 } else { 0x8011B3C0 };
            }
            0x8011B3C0 => {
                cyc += 2;
                p.r[31] = 0x8011B3C8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x8011B3C8 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011B580; return; }
                cur_pc = 0x8011B3E0;
            }
            0x8011B3E0 => {
                cyc += 28;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011B454 } else { 0x8011B450 };
            }
            0x8011B450 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011B454;
            }
            0x8011B454 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B494 } else { 0x8011B460 };
            }
            0x8011B460 => {
                cyc += 2;
                p.r[31] = 0x8011B468;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011B468 => {
                cyc += 11;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8011B4B0; return; }
                cur_pc = 0x8011B494;
            }
            0x8011B494 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[6] = p.r32(p.r[21].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011B4B0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FC928; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b4b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B4B0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011B580 } else { 0x8011B4C0 };
            }
            0x8011B4C0 => {
                cyc += 24;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = p.r32(p.r[22]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[20]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[3] = p.r32(p.r[20]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011B524 } else { 0x8011B520 };
            }
            0x8011B520 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011B524;
            }
            0x8011B524 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B564 } else { 0x8011B530 };
            }
            0x8011B530 => {
                cyc += 2;
                p.r[31] = 0x8011B538;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011B538 => {
                cyc += 11;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011B580 } else { 0x8011B564 };
            }
            0x8011B564 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[6] = p.r32(p.r[22].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011B580;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FC928; return;
            }
            0x8011B580 => {
                cyc += 2;
                p.r[31] = 0x8011B588;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011BBD4; return;
            }
            0x8011B588 => {
                cyc += 7;
                p.r[20] = p.r[20].wrapping_add(0x00000854);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                if b_taken { p.cycles = cyc; p.pc = 0x8011B168; return; }
                cur_pc = 0x8011B5A4;
            }
            0x8011B5A4 => {
                cyc += 2;
                p.r[31] = 0x8011B5AC;
                p.cycles = cyc; p.pc = 0x8011C248; return;
            }
            0x8011B5AC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x8011B63C } else { 0x8011B5BC };
            }
            0x8011B5BC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011B63C } else { 0x8011B5CC };
            }
            0x8011B5CC => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61EEB] & 0xFF;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B63C } else { 0x8011B5E0 };
            }
            0x8011B5E0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005DC));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000009;
                cur_pc = if b_taken { 0x8011B63C } else { 0x8011B5F0 };
            }
            0x8011B5F0 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005DC), p.r[2]);
                p.r[31] = 0x8011B600;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3304; return;
            }
            0x8011B600 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000658));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000003;
                cur_pc = if b_taken { 0x8011B628 } else { 0x8011B610 };
            }
            0x8011B610 => {
                cyc += 2;
                p.r[31] = 0x8011B618;
                p.cycles = cyc; p.pc = 0x8011090C; return;
            }
            0x8011B618 => {
                cyc += 4;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000D2;
                cur_pc = 0x8011B62C;
            }
            0x8011B628 => {
                cyc += 1;
                p.r[5] = 0x000001A4;
                cur_pc = 0x8011B62C;
            }
            0x8011B62C => {
                cyc += 2;
                p.r[31] = 0x8011B634;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            0x8011B634 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005C0), p.r[2]);
                cur_pc = 0x8011B63C;
            }
            0x8011B63C => {
                cyc += 2;
                p.r[31] = 0x8011B644;
                p.cycles = cyc; p.pc = 0x8010AED0; return;
            }
            0x8011B644 => {
                cyc += 2;
                p.r[31] = 0x8011B64C;
                p.cycles = cyc; p.pc = 0x8011E220; return;
            }
            0x8011B64C => {
                cyc += 2;
                p.r[31] = 0x8011B654;
                p.cycles = cyc; p.pc = 0x8011E7D8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b654(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B654 => {
                cyc += 2;
                p.r[31] = 0x8011B65C;
                p.cycles = cyc; p.pc = 0x800D3844; return;
            }
            0x8011B65C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B684 } else { 0x8011B668 };
            }
            0x8011B668 => {
                cyc += 2;
                p.r[31] = 0x8011B670;
                p.cycles = cyc; p.pc = 0x800D3A10; return;
            }
            0x8011B670 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B684 } else { 0x8011B67C };
            }
            0x8011B67C => {
                cyc += 2;
                p.r[31] = 0x8011B684;
                p.cycles = cyc; p.pc = 0x800D3944; return;
            }
            0x8011B684 => {
                cyc += 2;
                p.r[31] = 0x8011B68C;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x8011B68C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011B6F8 } else { 0x8011B69C };
            }
            0x8011B69C => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x8011B6A0;
            }
            0x8011B6A0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B6D0 } else { 0x8011B6B8 };
            }
            0x8011B6B8 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B90)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B6E4 } else { 0x8011B6D0 };
            }
            0x8011B6D0 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0xFFFF8B60)) as i16 as i32) as u32;
                p.r[31] = 0x8011B6E4;
                p.r[4] = 0x00000009;
                p.cycles = cyc; p.pc = 0x800D3304; return;
            }
            0x8011B6E4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011B6A0 } else { 0x8011B6F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011B6F8 => {
                cyc += 2;
                p.r[31] = 0x8011B700;
                p.cycles = cyc; p.pc = 0x800D3938; return;
            }
            0x8011B700 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B728 } else { 0x8011B70C };
            }
            0x8011B70C => {
                cyc += 2;
                p.r[31] = 0x8011B714;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D392C; return;
            }
            0x8011B714 => {
                cyc += 5;
                p.r[4] = 0x0000003F;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8011B728;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011B728 => {
                cyc += 2;
                p.r[31] = 0x8011B730;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x8011B730 => {
                cyc += 2;
                p.r[31] = 0x8011B738;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            0x8011B738 => {
                cyc += 2;
                p.r[31] = 0x8011B740;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x8011B740 => {
                cyc += 2;
                p.r[31] = 0x8011B748;
                p.cycles = cyc; p.pc = 0x8010C160; return;
            }
            0x8011B748 => {
                cyc += 2;
                p.r[31] = 0x8011B750;
                p.cycles = cyc; p.pc = 0x8010CC54; return;
            }
            0x8011B750 => {
                cyc += 2;
                p.r[31] = 0x8011B758;
                p.cycles = cyc; p.pc = 0x8010DD30; return;
            }
            0x8011B758 => {
                cyc += 2;
                p.r[31] = 0x8011B760;
                p.cycles = cyc; p.pc = 0x8010DE54; return;
            }
            0x8011B760 => {
                cyc += 2;
                p.r[31] = 0x8011B768;
                p.cycles = cyc; p.pc = 0x8010E040; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b768(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B768 => {
                cyc += 2;
                p.r[31] = 0x8011B770;
                p.cycles = cyc; p.pc = 0x8010F520; return;
            }
            0x8011B770 => {
                cyc += 2;
                p.r[31] = 0x8011B778;
                p.cycles = cyc; p.pc = 0x8010F9C0; return;
            }
            0x8011B778 => {
                cyc += 2;
                p.r[31] = 0x8011B780;
                p.cycles = cyc; p.pc = 0x801157D4; return;
            }
            0x8011B780 => {
                cyc += 2;
                p.r[31] = 0x8011B788;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011B788 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011B79C } else { 0x8011B794 };
            }
            0x8011B794 => {
                cyc += 2;
                p.r[31] = 0x8011B79C;
                p.cycles = cyc; p.pc = 0x801163B8; return;
            }
            0x8011B79C => {
                cyc += 2;
                p.r[31] = 0x8011B7A4;
                p.cycles = cyc; p.pc = 0x8011C3F8; return;
            }
            0x8011B7A4 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[29] = p.r[29].wrapping_add(0x000000B0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011B7D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000001;
                cur_pc = if b_taken { 0x8011B894 } else { 0x8011B7E8 };
            }
            0x8011B7E8 => {
                cyc += 13;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011B890 } else { 0x8011B81C };
            }
            0x8011B81C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B894 } else { 0x8011B834 };
            }
            0x8011B834 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B95)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B894 } else { 0x8011B84C };
            }
            0x8011B84C => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[2] as i32) < 4801 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011B890 } else { 0x8011B868 };
            }
            0x8011B868 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B80)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011B884 } else { 0x8011B880 };
            }
            0x8011B880 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011B884;
            }
            0x8011B884 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011B894 } else { 0x8011B890 };
            }
            0x8011B890 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x8011B894;
            }
            0x8011B894 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011B89C => {
                cyc += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = p.r[17] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007D00));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00007C96)) as i16 as i32) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011B900 } else { 0x8011B8FC };
            }
            0x8011B8FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011B8FC); return;
            }
            0x8011B900 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011B918 } else { 0x8011B90C };
            }
            0x8011B90C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8011B918 } else { 0x8011B914 };
            }
            0x8011B914 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011B914); return;
            }
            0x8011B918 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x8011B9B8 } else { 0x8011B92C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b92c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011B92C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011BBBC; return; }
                cur_pc = 0x8011B944;
            }
            0x8011B944 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011B964;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011B964 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011B978;
                p.cycles = cyc; p.pc = 0x80114E10; return;
            }
            0x8011B978 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011B9A4 } else { 0x8011B990 };
            }
            0x8011B990 => {
                cyc += 5;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018820C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011B9A4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x8011B9A4 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x8011BBBC; return;
            }
            0x8011B9B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011BA3C } else { 0x8011B9C0 };
            }
            0x8011B9C0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011BBBC; return; }
                cur_pc = 0x8011B9D8;
            }
            0x8011B9D8 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011B9F8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011B9F8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011BA28 } else { 0x8011BA10 };
            }
            0x8011BA10 => {
                cyc += 5;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018820C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011BA24;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x8011BA24 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8011BA28;
            }
            0x8011BA28 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8011BBBC; return;
            }
            0x8011BA3C => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8011BAC0 } else { 0x8011BA44 };
            }
            0x8011BA44 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011BBBC; return; }
                cur_pc = 0x8011BA5C;
            }
            0x8011BA5C => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011BA7C;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011BA7C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8011BAAC } else { 0x8011BA94 };
            }
            0x8011BA94 => {
                cyc += 5;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018820C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011BAA8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x8011BAA8 => {
                cyc += 1;
                p.r[2] = 0x00000002;
                cur_pc = 0x8011BAAC;
            }
            0x8011BAAC => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8011BBBC; return;
            }
            0x8011BAC0 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011BBBC; return; }
                cur_pc = 0x8011BAC8;
            }
            0x8011BAC8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BAC)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011BBBC; return; }
                cur_pc = 0x8011BAE0;
            }
            0x8011BAE0 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011BAF4;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x8011BAF4 => {
                cyc += 12;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187B10;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BAC), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00000FA0), p.r[2] as u8);
                p.r[31] = 0x8011BB24;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011BE10; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011bb24(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011BB24 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005C0), p.r[2]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011BB90 } else { 0x8011BB3C };
            }
            0x8011BB3C => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x8011BB68 } else { 0x8011BB44 };
            }
            0x8011BB44 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61EF4] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000004;
                cur_pc = if b_taken { 0x8011BB60 } else { 0x8011BB58 };
            }
            0x8011BB58 => {
                cyc += 2;
                p.r[5] = 0x000000D2;
                cur_pc = 0x8011BBB4;
            }
            0x8011BB60 => {
                cyc += 2;
                p.r[5] = 0x000001A4;
                cur_pc = 0x8011BBB4;
            }
            0x8011BB68 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BD0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000003;
                cur_pc = if b_taken { 0x8011BB88 } else { 0x8011BB80 };
            }
            0x8011BB80 => {
                cyc += 2;
                p.r[5] = 0x000000D2;
                cur_pc = 0x8011BBB4;
            }
            0x8011BB88 => {
                cyc += 2;
                p.r[5] = 0x000001A4;
                cur_pc = 0x8011BBB4;
            }
            0x8011BB90 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BD0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8011BBB0 } else { 0x8011BBA8 };
            }
            0x8011BBA8 => {
                cyc += 2;
                p.r[5] = 0x000000D2;
                cur_pc = 0x8011BBB4;
            }
            0x8011BBB0 => {
                cyc += 1;
                p.r[5] = 0x000001A4;
                cur_pc = 0x8011BBB4;
            }
            0x8011BBB4 => {
                cyc += 2;
                p.r[31] = 0x8011BBBC;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            0x8011BBBC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011BBD4 => {
                cyc += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF9092)) as i16 as i32) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011BC38 } else { 0x8011BC34 };
            }
            0x8011BC34 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011BC34); return;
            }
            0x8011BC38 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011BC50 } else { 0x8011BC44 };
            }
            0x8011BC44 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8011BC50 } else { 0x8011BC4C };
            }
            0x8011BC4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011BC4C); return;
            }
            0x8011BC50 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011BCC4 } else { 0x8011BC64 };
            }
            0x8011BC64 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011BDFC; return; }
                cur_pc = 0x8011BC7C;
            }
            0x8011BC7C => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BC9C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011BC9C => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[31] = 0x8011BCB0;
                p.cycles = cyc; p.pc = 0x80114E10; return;
            }
            0x8011BCB0 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x8011BDFC; return;
            }
            0x8011BCC4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x8011BD1C } else { 0x8011BCCC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011bccc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011BCCC => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011BDFC } else { 0x8011BCE4 };
            }
            0x8011BCE4 => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BD04;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011BD04 => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), p.r[2] as u8);
                cur_pc = 0x8011BDFC;
            }
            0x8011BD1C => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8011BD74 } else { 0x8011BD24 };
            }
            0x8011BD24 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8011BDFC } else { 0x8011BD3C };
            }
            0x8011BD3C => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BD5C;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x8011BD5C => {
                cyc += 6;
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), p.r[2] as u8);
                cur_pc = 0x8011BDFC;
            }
            0x8011BD74 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) > 0;
                cur_pc = if b_taken { 0x8011BDFC } else { 0x8011BD7C };
            }
            0x8011BD7C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011BDCC } else { 0x8011BD94 };
            }
            0x8011BD94 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[31] = 0x8011BDA8;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x8011BDA8 => {
                cyc += 9;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80188B5C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8BC8), p.r[2] as u8);
                p.r[31] = 0x8011BDCC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011BE10; return;
            }
            0x8011BDCC => {
                cyc += 2;
                p.r[31] = 0x8011BDD4;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011BDD4 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011BDFC } else { 0x8011BDE0 };
            }
            0x8011BDE0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011BDFC } else { 0x8011BDF4 };
            }
            0x8011BDF4 => {
                cyc += 2;
                p.r[31] = 0x8011BDFC;
                p.cycles = cyc; p.pc = 0x800F603C; return;
            }
            0x8011BDFC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011BE10 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = if b_taken { 0x8011BE98 } else { 0x8011BE4C };
            }
            0x8011BE4C => {
                cyc += 17;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x000000AD), p.r[2] as u8);
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000006DC);
                p.r[20] = p.r[17].wrapping_add(0x0000014C);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FF4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005DC));
                p.r[21] = p.r32(p.r[2]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000810));
                p.r[30] = p.r32(p.r[17].wrapping_add(0x000000CC));
                let b_taken = p.r[3] != 0u32;
                p.r[22] = p.r[17].wrapping_add(0x0000009C);
                if b_taken { p.cycles = cyc; p.pc = 0x8011C208; return; }
                cur_pc = 0x8011BE90;
            }
            0x8011BE90 => {
                cyc += 2;
                p.r[2] = 0x000000C0;
                cur_pc = 0x8011BEF0;
            }
            0x8011BE98 => {
                cyc += 16;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018D650;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[21] = p.r32(p.r[2]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000850));
                p.r[30] = p.r32(p.r[17].wrapping_add(0x00000098));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x0000071C);
                p.r[20] = p.r[17].wrapping_add(0x000004FC);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[22] = p.r[17].wrapping_add(0x0000006C);
                cur_pc = if b_taken { 0x8011BEE4 } else { 0x8011BED8 };
            }
            0x8011BED8 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000007D), 0u32 as u8);
                p.r[2] = 0x000000C0;
                cur_pc = 0x8011BEF0;
            }
            0x8011BEE4 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000007D), p.r[2] as u8);
                p.r[2] = 0x000000C0;
                cur_pc = 0x8011BEF0;
            }
            0x8011BEF0 => {
                cyc += 2;
                let b_taken = p.r[19] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011BF38; return; }
                cur_pc = 0x8011BEF8;
            }
            0x8011BEF8 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8011BF60 } else { 0x8011BF00 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011bf00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011BF00 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8011BF20;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x8011BF20 => {
                cyc += 6;
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[16], 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x8011BF60;
            }
            0x8011BF38 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011BF60 } else { 0x8011BF48 };
            }
            0x8011BF48 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8011BF60;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x8011BF60 => {
                cyc += 2;
                p.r[31] = 0x8011BF68;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011BF68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8011BF80 } else { 0x8011BF70 };
            }
            0x8011BF70 => {
                cyc += 2;
                p.r[31] = 0x8011BF78;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8011BF78 => {
                cyc += 2;
                p.r[2] = 0x00000060;
                cur_pc = 0x8011BF8C;
            }
            0x8011BF80 => {
                cyc += 2;
                p.r[31] = 0x8011BF88;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8011BF88 => {
                cyc += 1;
                p.r[2] = 0x00000060;
                cur_pc = 0x8011BF8C;
            }
            0x8011BF8C => {
                cyc += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = 0x00000030;
                cur_pc = if b_taken { 0x8011BFA4 } else { 0x8011BF94 };
            }
            0x8011BF94 => {
                cyc += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x8011BFA4 } else { 0x8011BF9C };
            }
            0x8011BF9C => {
                cyc += 2;
                let b_taken = p.r[19] != p.r[2];
                cur_pc = if b_taken { 0x8011BFC8 } else { 0x8011BFA4 };
            }
            0x8011BFA4 => {
                cyc += 2;
                p.r[31] = 0x8011BFAC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8011BFAC => {
                cyc += 2;
                p.r[31] = 0x8011BFB4;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x8011BFB4 => {
                cyc += 5;
                p.r[4] = 0x0000001A;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x8011C018; return;
            }
            0x8011BFC8 => {
                cyc += 2;
                p.r[31] = 0x8011BFD0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8011BFD0 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000019;
                cur_pc = if b_taken { 0x8011BFE8 } else { 0x8011BFDC };
            }
            0x8011BFDC => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011C014; return;
            }
            0x8011BFE8 => {
                cyc += 2;
                p.r[31] = 0x8011BFF0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8011BFF0 => {
                cyc += 6;
                p.r[3] = 0xAAAA0000;
                p.r[3] = 0xAAAAAAAB;
                p.op_multu(p.r[2], p.r[3]);
                p.r[8] = p.hi;
                p.r[31] = 0x8011C008;
                p.r[16] = p.r[8] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

