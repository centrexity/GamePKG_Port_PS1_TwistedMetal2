// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011B240 {
        if v_pc >= 0x8011A324 && v_pc <= 0x8011A594 { f_8011a324(p); return; }
        if v_pc >= 0x8011A59C && v_pc <= 0x8011A7CC { f_8011a59c(p); return; }
        if v_pc >= 0x8011A80C && v_pc <= 0x8011A988 { f_8011a80c(p); return; }
        if v_pc >= 0x8011A990 && v_pc <= 0x8011AB0C { f_8011a990(p); return; }
        if v_pc >= 0x8011AB14 && v_pc <= 0x8011ACA4 { f_8011ab14(p); return; }
        if v_pc >= 0x8011ACBC && v_pc <= 0x8011AE28 { f_8011acbc(p); return; }
        if v_pc >= 0x8011AE34 && v_pc <= 0x8011AFEC { f_8011ae34(p); return; }
        if v_pc >= 0x8011AFF4 && v_pc <= 0x8011B228 { f_8011aff4(p); return; }
    } else {
        if v_pc >= 0x8011B240 && v_pc <= 0x8011B2E8 { f_8011b240(p); return; }
        if v_pc >= 0x8011B2F4 && v_pc <= 0x8011B394 { f_8011b2f4(p); return; }
        if v_pc >= 0x8011B39C && v_pc <= 0x8011B564 { f_8011b39c(p); return; }
        if v_pc >= 0x8011B580 && v_pc <= 0x8011B668 { f_8011b580(p); return; }
        if v_pc >= 0x8011B670 && v_pc <= 0x8011B758 { f_8011b670(p); return; }
        if v_pc >= 0x8011B760 && v_pc <= 0x8011B89C { f_8011b760(p); return; }
        if v_pc >= 0x8011B8FC && v_pc <= 0x8011BA44 { f_8011b8fc(p); return; }
        if v_pc >= 0x8011BA5C && v_pc <= 0x8011BBB0 { f_8011ba5c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8011a324(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A324 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001004);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A340 => {
                p.cycles += 14;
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
                p.pc = if b_taken { 0x8011A380 } else { 0x8011A378 };
            }
            0x8011A378 => {
                p.cycles += 2;
                p.r[31] = 0x8011A380;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8011A3A0;
                return;
            }
            0x8011A380 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A390 => {
                p.cycles += 4;
                p.r[2] = 0x80190000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFF8B5C)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A3A0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x42A0;
                p.pc = 0x8011A3A4;
            }
            0x8011A3A4 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5C), p.r[4] as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7AC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011A3A4 } else { 0x8011A3BC };
                if p.cycles >= p.next_event { return; }
            }
            0x8011A3BC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A3C4 => {
                p.cycles += 11;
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
                p.pc = j_tgt;
                return;
            }
            0x8011A3F0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x000005E0), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A3FC => {
                p.cycles += 47;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[16] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[2] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007B10);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007AD4);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5] << 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FEC);
                p.r[3] = p.r[16] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[7]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FF4);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[5]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A5C);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[16]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001004);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B14), p.r[5] as u16);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[6]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B10), p.r[16] as u16);
                p.r[31] = 0x8011A4B8;
                p.pc = 0x800E7ED4;
                return;
            }
            0x8011A4B8 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A98);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x8011A4DC;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FD550;
                return;
            }
            0x8011A4DC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011A4F4 } else { 0x8011A4EC };
            }
            0x8011A4EC => {
                p.cycles += 2;
                p.r[31] = 0x8011A4F4;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800E7380;
                return;
            }
            0x8011A4F4 => {
                p.cycles += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A20);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00007B10), p.r[16] as u16);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[31] = 0x8011A528;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80149604;
                return;
            }
            0x8011A528 => {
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
            0x8011A54C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011A56C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011D8F4;
                return;
            }
            0x8011A56C => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8011A5B4 } else { 0x8011A578 };
                if b_taken { return; }
            }
            0x8011A578 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011A59C } else { 0x8011A594 };
                if b_taken { return; }
            }
            0x8011A594 => {
                p.cycles += 2;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011A5AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a59c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A59C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000648), p.r[2]);
                p.pc = 0x8011A5AC;
            }
            0x8011A5AC => {
                p.cycles += 2;
                p.r[31] = 0x8011A5B4;
                p.pc = 0x8011A5CC;
                return;
            }
            0x8011A5B4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A5CC => {
                p.cycles += 42;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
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
                p.r[20] = p.r[20].wrapping_add(0xFFFF8B5C);
                p.r[20] = p.r[16].wrapping_add(p.r[20]);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00007AD4);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5] << 2;
                p.r[19] = p.r[18].wrapping_add(p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[6] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8B38);
                p.r[3] = p.r[17] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[6]);
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFD650);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A5C);
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[17]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B62), p.r[5] as u16);
                p.r[31] = 0x8011A674;
                p.pc = 0x800EC98C;
                return;
            }
            0x8011A674 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A98);
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B60), p.r[17] as u16);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011A69C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800FFEFC;
                return;
            }
            0x8011A69C => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A20);
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B60), p.r[17] as u16);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000032);
                p.w32(p.r[2].wrapping_add(0x00000118), p.r[17]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[31] = 0x8011A6D4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80149604;
                return;
            }
            0x8011A6D4 => {
                p.cycles += 2;
                p.r[31] = 0x8011A6DC;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800D3C7C;
                return;
            }
            0x8011A6DC => {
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
            0x8011A700 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF50);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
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
                p.pc = 0x80129AF8;
                return;
            }
            0x8011A734 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011A760 } else { 0x8011A740 };
            }
            0x8011A740 => {
                p.cycles += 2;
                p.r[31] = 0x8011A748;
                p.pc = 0x80117B40;
                return;
            }
            0x8011A748 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011A760 } else { 0x8011A758 };
            }
            0x8011A758 => {
                p.cycles += 2;
                p.r[31] = 0x8011A760;
                p.pc = 0x80128138;
                return;
            }
            0x8011A760 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011AA70 } else { 0x8011A770 };
                if b_taken { return; }
            }
            0x8011A770 => {
                p.cycles += 5;
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00007B10);
                p.r[21] = p.r[20].wrapping_add(0x000006FC);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8011A784;
            }
            0x8011A784 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FEC);
                p.r[3] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AA70 } else { 0x8011A7A4 };
                if b_taken { return; }
            }
            0x8011A7A4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x8011A7B0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011C400;
                return;
            }
            0x8011A7B0 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011A878 } else { 0x8011A7B8 };
                if b_taken { return; }
            }
            0x8011A7B8 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00007D00));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011A878 } else { 0x8011A7CC };
                if b_taken { return; }
            }
            0x8011A7CC => {
                p.cycles += 16;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF820C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000F10));
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF8210));
                p.r[8] = p.r32(p.r[20].wrapping_add(0x00000F14));
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFF8214));
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000F18));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000704));
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[4] = p.r[4].wrapping_sub(p.r[8]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011A810 } else { 0x8011A80C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a80c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A80C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011A810;
            }
            0x8011A810 => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011A85C } else { 0x8011A828 };
            }
            0x8011A828 => {
                p.cycles += 2;
                p.r[31] = 0x8011A830;
                p.pc = 0x80138888;
                return;
            }
            0x8011A830 => {
                p.cycles += 11;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011A878 } else { 0x8011A85C };
            }
            0x8011A85C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00007BA0));
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000F24));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011A874;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800FC928;
                return;
            }
            0x8011A874 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8011A878;
            }
            0x8011A878 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.pc = if b_taken { 0x8011A93C } else { 0x8011A880 };
            }
            0x8011A880 => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8514));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011A93C } else { 0x8011A894 };
            }
            0x8011A894 => {
                p.cycles += 16;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF8A20));
                p.r[6] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF8A24));
                p.r[7] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFF8A28));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[21].wrapping_add(0x0000081C));
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011A8D8 } else { 0x8011A8D4 };
            }
            0x8011A8D4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011A8D8;
            }
            0x8011A8D8 => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011A924 } else { 0x8011A8F0 };
            }
            0x8011A8F0 => {
                p.cycles += 2;
                p.r[31] = 0x8011A8F8;
                p.pc = 0x80138888;
                return;
            }
            0x8011A8F8 => {
                p.cycles += 11;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011A93C } else { 0x8011A924 };
            }
            0x8011A924 => {
                p.cycles += 6;
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF83B4));
                p.r[6] = p.r32(p.r[21].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011A93C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FC928;
                return;
            }
            0x8011A93C => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FF4);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8011A95C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8011DB74;
                return;
            }
            0x8011A95C => {
                p.cycles += 2;
                p.r[31] = 0x8011A964;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011B89C;
                return;
            }
            0x8011A964 => {
                p.cycles += 3;
                p.r[4] = p.r[17] << 16;
                p.r[31] = 0x8011A970;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CBD0;
                return;
            }
            0x8011A970 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D4));
                                let b_taken = p.r[2] == p.r[17];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011A990 } else { 0x8011A980 };
                if b_taken { return; }
            }
            0x8011A980 => {
                p.cycles += 2;
                p.r[31] = 0x8011A988;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011A988 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011A998 } else { 0x8011A990 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a990(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A990 => {
                p.cycles += 2;
                p.r[31] = 0x8011A998;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80102BE8;
                return;
            }
            0x8011A998 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AA20 } else { 0x8011A9A8 };
            }
            0x8011A9A8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000600));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011A9D4 } else { 0x8011A9B8 };
            }
            0x8011A9B8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00007B24));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00007B28));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.pc = 0x8011AA48;
            }
            0x8011A9D4 => {
                p.cycles += 19;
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
                p.pc = 0x8011AA48;
            }
            0x8011AA20 => {
                p.cycles += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x8011AA48;
            }
            0x8011AA48 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8011AA58;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x801563BC;
                return;
            }
            0x8011AA58 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[19] = p.r[19].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011A784 } else { 0x8011AA70 };
                if b_taken { return; }
            }
            0x8011AA70 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011ABF4 } else { 0x8011AA80 };
                if b_taken { return; }
            }
            0x8011AA80 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x000001BC)) as u32;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x000001BA)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x000001BC), p.r[2] as u16);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8011AAF0 } else { 0x8011AA98 };
            }
            0x8011AA98 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8011AAE4 } else { 0x8011AAAC };
            }
            0x8011AAAC => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x24;
                p.r[6] = 0u32 | 0x96;
                p.r[31] = 0x8011AABC;
                p.r[7] = 0u32 | 0x24;
                p.pc = 0x80114284;
                return;
            }
            0x8011AABC => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32 | 0xA0;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000B94);
                p.r[31] = 0x8011AAD4;
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x801136B8;
                return;
            }
            0x8011AAD4 => {
                p.cycles += 2;
                p.r[31] = 0x8011AADC;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x801142B0;
                return;
            }
            0x8011AADC => {
                p.cycles += 2;
                p.pc = 0x8011AB0C;
            }
            0x8011AAE4 => {
                p.cycles += 3;
                p.w16(p.r[28].wrapping_add(0x000001BA), 0u32 as u16);
                p.pc = 0x8011AB08;
            }
            0x8011AAF0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011AB0C } else { 0x8011AB04 };
            }
            0x8011AB04 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x000001BA), p.r[2] as u16);
                p.pc = 0x8011AB08;
            }
            0x8011AB08 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x000001BC), 0u32 as u16);
                p.pc = 0x8011AB0C;
            }
            0x8011AB0C => {
                p.cycles += 2;
                p.r[31] = 0x8011AB14;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ab14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011AB14 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005F8), p.r[3]);
                p.r[31] = 0x8011AB30;
                p.pc = 0x8015531C;
                return;
            }
            0x8011AB30 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005FC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005FC), p.r[3]);
                p.r[3] = if (p.r[3] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8011AB68 } else { 0x8011AB50 };
            }
            0x8011AB50 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.r[31] = 0x8011AB60;
                p.pc = 0x8011EFDC;
                return;
            }
            0x8011AB60 => {
                p.cycles += 2;
                p.pc = 0x8011AB7C;
            }
            0x8011AB68 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F8));
                                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011AB84 } else { 0x8011AB7C };
            }
            0x8011AB7C => {
                p.cycles += 2;
                p.r[31] = 0x8011AB84;
                p.pc = 0x8011EDD0;
                return;
            }
            0x8011AB84 => {
                p.cycles += 16;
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
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x8011ABD0 } else { 0x8011ABC4 };
            }
            0x8011ABC4 => {
                p.cycles += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0xFFFF938A), p.r[2] as u16);
                p.pc = 0x8011ABD0;
            }
            0x8011ABD0 => {
                p.cycles += 2;
                p.r[31] = 0x8011ABD8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CD8;
                return;
            }
            0x8011ABD8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011B138 } else { 0x8011ABE4 };
                if b_taken { return; }
            }
            0x8011ABE4 => {
                p.cycles += 2;
                p.r[31] = 0x8011ABEC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D181C;
                return;
            }
            0x8011ABEC => {
                p.cycles += 2;
                p.pc = 0x8011B138;
                return;
            }
            0x8011ABF4 => {
                p.cycles += 15;
                p.r[13] = 0u32.wrapping_add(0u32);
                p.r[30] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[12] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[15] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[11] = 0u32.wrapping_add(0u32);
                p.r[23] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[10] = 0u32 | 0x64;
                p.r[21] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[20] = 0u32 | 0x7D00;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[15]);
                p.pc = if b_taken { 0x8011AF04 } else { 0x8011AC30 };
                if b_taken { return; }
            }
            0x8011AC30 => {
                p.cycles += 5;
                p.r[14] = 0x80190000;
                p.r[14] = p.r[14].wrapping_add(0xFFFF8B5C);
                p.r[19] = p.r[14].wrapping_add(0x0000000A);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[8] = p.r[14].wrapping_add(0u32);
                p.pc = 0x8011AC44;
            }
            0x8011AC44 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011AEE8 } else { 0x8011AC5C };
                if b_taken { return; }
            }
            0x8011AC5C => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[13] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AC80 } else { 0x8011AC78 };
            }
            0x8011AC78 => {
                p.cycles += 2;
                p.r[13] = p.r[3].wrapping_add(0u32);
                p.r[22] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011AC80;
            }
            0x8011AC80 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0xFFFF90DC)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[11] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011ACA4 } else { 0x8011AC9C };
            }
            0x8011AC9C => {
                p.cycles += 2;
                p.r[11] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[17]);
                p.pc = 0x8011ACA4;
            }
            0x8011ACA4 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011ACC4 } else { 0x8011ACBC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011acbc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011ACBC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011ACF0 } else { 0x8011ACC4 };
            }
            0x8011ACC4 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B6C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 241 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[10] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8011ACF0 } else { 0x8011ACE0 };
            }
            0x8011ACE0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011ACF0 } else { 0x8011ACE8 };
            }
            0x8011ACE8 => {
                p.cycles += 2;
                p.r[10] = p.r[4].wrapping_add(0u32);
                p.r[23] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011ACF0;
            }
            0x8011ACF0 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[5] as i32) < 4800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8011AD10 } else { 0x8011AD0C };
            }
            0x8011AD0C => {
                p.cycles += 1;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.pc = 0x8011AD10;
            }
            0x8011AD10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AD20 } else { 0x8011AD18 };
            }
            0x8011AD18 => {
                p.cycles += 2;
                p.r[12] = p.r[5].wrapping_add(0u32);
                p.r[30] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011AD20;
            }
            0x8011AD20 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011ADA4 } else { 0x8011AD38 };
            }
            0x8011AD38 => {
                p.cycles += 8;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[11]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[13]);
                p.r[31] = 0x8011AD58;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[14]);
                p.pc = 0x8015531C;
                return;
            }
            0x8011AD58 => {
                p.cycles += 19;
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
                p.pc = 0x8011ADB4;
            }
            0x8011ADA4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011AE00 } else { 0x8011ADB0 };
            }
            0x8011ADB0 => {
                p.cycles += 1;
                p.r[2] = if (p.r[5] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = 0x8011ADB4;
            }
            0x8011ADB4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AE18 } else { 0x8011ADBC };
            }
            0x8011ADBC => {
                p.cycles += 14;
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
                p.pc = if b_taken { 0x8011AE18 } else { 0x8011ADF4 };
            }
            0x8011ADF4 => {
                p.cycles += 3;
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[21] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011AE18;
            }
            0x8011AE00 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011AE18 } else { 0x8011AE08 };
            }
            0x8011AE08 => {
                p.cycles += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[15] = p.r[15].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[15]);
                p.pc = 0x8011AE18;
            }
            0x8011AE18 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[4] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w16(p.r[19].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = if b_taken { 0x8011AEA8 } else { 0x8011AE28 };
                if b_taken { return; }
            }
            0x8011AE28 => {
                p.cycles += 3;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[8].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011AE34;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ae34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011AE34 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[4];
                p.pc = if b_taken { 0x8011AE94 } else { 0x8011AE3C };
            }
            0x8011AE3C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011AE94 } else { 0x8011AE54 };
            }
            0x8011AE54 => {
                p.cycles += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011AE94 } else { 0x8011AE7C };
            }
            0x8011AE7C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B66)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[7].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x8011AE94;
            }
            0x8011AE94 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011AE34 } else { 0x8011AEA8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011AEA8 => {
                p.cycles += 5;
                p.r[2] = (p.r16(p.r[19].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16].wrapping_add(p.r[14]);
                p.pc = if b_taken { 0x8011AED0 } else { 0x8011AEBC };
            }
            0x8011AEBC => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                p.pc = 0x8011AEEC;
            }
            0x8011AED0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x8011AEE8;
            }
            0x8011AEE8 => {
                p.cycles += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                p.pc = 0x8011AEEC;
            }
            0x8011AEEC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011AC44 } else { 0x8011AF04 };
                if b_taken { return; }
            }
            0x8011AF04 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) < 0;
                p.r[2] = p.r[22] << 5;
                p.pc = if b_taken { 0x8011AF30 } else { 0x8011AF0C };
            }
            0x8011AF0C => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                p.pc = 0x8011AF30;
            }
            0x8011AF30 => {
                p.cycles += 5;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[15] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[9] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011AF4C } else { 0x8011AF44 };
            }
            0x8011AF44 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011AFEC } else { 0x8011AF4C };
            }
            0x8011AF4C => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) < 0;
                p.r[2] = p.r[23] << 5;
                p.pc = if b_taken { 0x8011B0C4 } else { 0x8011AF54 };
                if b_taken { return; }
            }
            0x8011AF54 => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF90E0)) as u32;
                p.r[2] = 0u32 | 0x2;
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
                p.pc = 0x80138888;
                return;
            }
            0x8011AFA8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011AFD8 } else { 0x8011AFB4 };
            }
            0x8011AFB4 => {
                p.cycles += 9;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF90E2)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                p.pc = 0x8011AFD8;
            }
            0x8011AFD8 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.pc = 0x8011B0C4;
                return;
            }
            0x8011AFEC => {
                p.cycles += 2;
                let b_taken = (p.r[9] as i32) > 0;
                p.pc = if b_taken { 0x8011B0C4 } else { 0x8011AFF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011aff4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011AFF4 => {
                p.cycles += 2;
                let b_taken = (p.r[30] as i32) < 0;
                p.r[2] = p.r[30] << 5;
                p.pc = if b_taken { 0x8011B030 } else { 0x8011AFFC };
            }
            0x8011AFFC => {
                p.cycles += 12;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF8B5D)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011B030 } else { 0x8011B02C };
            }
            0x8011B02C => {
                p.cycles += 1;
                p.r[21] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011B030;
            }
            0x8011B030 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) < 0;
                p.r[2] = p.r[21] << 5;
                p.pc = if b_taken { 0x8011B0C4 } else { 0x8011B038 };
            }
            0x8011B038 => {
                p.cycles += 35;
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
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[4], p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.r[3] = 0u32 | 0x258;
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
                p.pc = 0x8011B0C4;
            }
            0x8011B0C4 => {
                p.cycles += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x8011B138 } else { 0x8011B0D4 };
            }
            0x8011B0D4 => {
                p.cycles += 4;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[15] as i32) < 0;
                p.r[2] = p.r[15] << 5;
                p.pc = if b_taken { 0x8011B138 } else { 0x8011B0E4 };
            }
            0x8011B0E4 => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[15]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[3] as u8);
                p.r[3] = 0u32 | 0xE10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x64;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B6C), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0xFFFF90E4), p.r[3] as u16);
                p.pc = 0x8011B138;
            }
            0x8011B138 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011B5A4 } else { 0x8011B148 };
                if b_taken { return; }
            }
            0x8011B148 => {
                p.cycles += 8;
                p.r[21] = 0x80190000;
                p.r[21] = p.r[21].wrapping_add(0xFFFF820C);
                p.r[22] = p.r[21].wrapping_add(0x00000814);
                p.r[23] = 0x80190000;
                p.r[23] = p.r[23].wrapping_add(0xFFFF8B5C);
                p.r[20] = p.r[23].wrapping_add(0x00000744);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[19] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8011B168;
            }
            0x8011B168 => {
                p.cycles += 2;
                p.r[31] = 0x8011B170;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011B7D8;
                return;
            }
            0x8011B170 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011B1B8 } else { 0x8011B17C };
            }
            0x8011B17C => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B38);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF90F8), p.r[2]);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x8011B1A4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011C4A0;
                return;
            }
            0x8011B1A4 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8B68), 0u32 as u16);
                p.pc = 0x8011B1D8;
            }
            0x8011B1B8 => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF90F8), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x8011B1D8;
            }
            0x8011B1D8 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B90)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B200 } else { 0x8011B1F0 };
            }
            0x8011B1F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F0));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x70;
                p.pc = if b_taken { 0x8011B228 } else { 0x8011B200 };
            }
            0x8011B200 => {
                p.cycles += 8;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFD650);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r[16].wrapping_add(p.r[23]);
                p.r[31] = 0x8011B220;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011DB74;
                return;
            }
            0x8011B220 => {
                p.cycles += 2;
                p.pc = 0x8011B3C8;
                return;
            }
            0x8011B228 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B364 } else { 0x8011B240 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b240(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B240 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x8011B2B4 } else { 0x8011B248 };
            }
            0x8011B248 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 49 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B344 } else { 0x8011B250 };
                if b_taken { return; }
            }
            0x8011B250 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x8011B27C } else { 0x8011B258 };
            }
            0x8011B258 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 17 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B334 } else { 0x8011B260 };
                if b_taken { return; }
            }
            0x8011B260 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B3A4 } else { 0x8011B268 };
                if b_taken { return; }
            }
            0x8011B268 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B33C } else { 0x8011B274 };
                if b_taken { return; }
            }
            0x8011B274 => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B27C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x50;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 81 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B354 } else { 0x8011B288 };
                if b_taken { return; }
            }
            0x8011B288 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x8011B2A0 } else { 0x8011B290 };
            }
            0x8011B290 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B34C } else { 0x8011B298 };
                if b_taken { return; }
            }
            0x8011B298 => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B2A0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B35C } else { 0x8011B2AC };
                if b_taken { return; }
            }
            0x8011B2AC => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B2B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 177 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B384 } else { 0x8011B2C0 };
                if b_taken { return; }
            }
            0x8011B2C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x8011B2FC } else { 0x8011B2C8 };
                if b_taken { return; }
            }
            0x8011B2C8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 145 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B374 } else { 0x8011B2D0 };
                if b_taken { return; }
            }
            0x8011B2D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x80;
                p.pc = if b_taken { 0x8011B2E8 } else { 0x8011B2D8 };
            }
            0x8011B2D8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B36C } else { 0x8011B2E0 };
                if b_taken { return; }
            }
            0x8011B2E0 => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B2E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B37C } else { 0x8011B2F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b2f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B2F4 => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B2FC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 209 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B394 } else { 0x8011B308 };
            }
            0x8011B308 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x8011B320 } else { 0x8011B310 };
            }
            0x8011B310 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B38C } else { 0x8011B318 };
            }
            0x8011B318 => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B320 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011B39C } else { 0x8011B32C };
                if b_taken { return; }
            }
            0x8011B32C => {
                p.cycles += 2;
                p.pc = 0x8011B3A4;
                return;
            }
            0x8011B334 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x3C;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B33C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x24;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B344 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x26;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B34C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x28;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B354 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x2A;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B35C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x2C;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B364 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x2E;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B36C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x30;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B374 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x32;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B37C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x34;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B384 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x36;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B38C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x38;
                p.pc = 0x8011B3A0;
                return;
            }
            0x8011B394 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x3A;
                p.pc = 0x8011B3A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b39c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B39C => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x41;
                p.pc = 0x8011B3A0;
            }
            0x8011B3A0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011B3A4;
            }
            0x8011B3A4 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.pc = if b_taken { 0x8011B3C8 } else { 0x8011B3AC };
            }
            0x8011B3AC => {
                p.cycles += 2;
                p.r[31] = 0x8011B3B4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D3638;
                return;
            }
            0x8011B3B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B3C8 } else { 0x8011B3C0 };
            }
            0x8011B3C0 => {
                p.cycles += 2;
                p.r[31] = 0x8011B3C8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D3464;
                return;
            }
            0x8011B3C8 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011B580 } else { 0x8011B3E0 };
                if b_taken { return; }
            }
            0x8011B3E0 => {
                p.cycles += 28;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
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
                p.pc = if b_taken { 0x8011B454 } else { 0x8011B450 };
            }
            0x8011B450 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011B454;
            }
            0x8011B454 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B494 } else { 0x8011B460 };
            }
            0x8011B460 => {
                p.cycles += 2;
                p.r[31] = 0x8011B468;
                p.pc = 0x80138888;
                return;
            }
            0x8011B468 => {
                p.cycles += 11;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011B4B0 } else { 0x8011B494 };
            }
            0x8011B494 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[6] = p.r32(p.r[21].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011B4B0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FC928;
                return;
            }
            0x8011B4B0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011B580 } else { 0x8011B4C0 };
                if b_taken { return; }
            }
            0x8011B4C0 => {
                p.cycles += 24;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011B524 } else { 0x8011B520 };
            }
            0x8011B520 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011B524;
            }
            0x8011B524 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B564 } else { 0x8011B530 };
            }
            0x8011B530 => {
                p.cycles += 2;
                p.r[31] = 0x8011B538;
                p.pc = 0x80138888;
                return;
            }
            0x8011B538 => {
                p.cycles += 11;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[15] = p.hi;
                p.r[4] = ((p.r[15] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011B580 } else { 0x8011B564 };
                if b_taken { return; }
            }
            0x8011B564 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[6] = p.r32(p.r[22].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8011B580;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800FC928;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b580(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B580 => {
                p.cycles += 2;
                p.r[31] = 0x8011B588;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011BBD4;
                return;
            }
            0x8011B588 => {
                p.cycles += 7;
                p.r[20] = p.r[20].wrapping_add(0x00000854);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011B168 } else { 0x8011B5A4 };
                if b_taken { return; }
            }
            0x8011B5A4 => {
                p.cycles += 2;
                p.r[31] = 0x8011B5AC;
                p.pc = 0x8011C248;
                return;
            }
            0x8011B5AC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8011B63C } else { 0x8011B5BC };
            }
            0x8011B5BC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011B63C } else { 0x8011B5CC };
            }
            0x8011B5CC => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00007BAC)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B63C } else { 0x8011B5E0 };
            }
            0x8011B5E0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005DC));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8011B63C } else { 0x8011B5F0 };
            }
            0x8011B5F0 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005DC), p.r[2]);
                p.r[31] = 0x8011B600;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3304;
                return;
            }
            0x8011B600 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000658));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011B628 } else { 0x8011B610 };
            }
            0x8011B610 => {
                p.cycles += 2;
                p.r[31] = 0x8011B618;
                p.pc = 0x8011090C;
                return;
            }
            0x8011B618 => {
                p.cycles += 4;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xD2;
                p.pc = 0x8011B62C;
            }
            0x8011B628 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1A4;
                p.pc = 0x8011B62C;
            }
            0x8011B62C => {
                p.cycles += 2;
                p.r[31] = 0x8011B634;
                p.pc = 0x800D181C;
                return;
            }
            0x8011B634 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005C0), p.r[2]);
                p.pc = 0x8011B63C;
            }
            0x8011B63C => {
                p.cycles += 2;
                p.r[31] = 0x8011B644;
                p.pc = 0x8010AED0;
                return;
            }
            0x8011B644 => {
                p.cycles += 2;
                p.r[31] = 0x8011B64C;
                p.pc = 0x8011E220;
                return;
            }
            0x8011B64C => {
                p.cycles += 2;
                p.r[31] = 0x8011B654;
                p.pc = 0x8011E7D8;
                return;
            }
            0x8011B654 => {
                p.cycles += 2;
                p.r[31] = 0x8011B65C;
                p.pc = 0x800D3844;
                return;
            }
            0x8011B65C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B684 } else { 0x8011B668 };
                if b_taken { return; }
            }
            0x8011B668 => {
                p.cycles += 2;
                p.r[31] = 0x8011B670;
                p.pc = 0x800D3A10;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b670(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B670 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B684 } else { 0x8011B67C };
            }
            0x8011B67C => {
                p.cycles += 2;
                p.r[31] = 0x8011B684;
                p.pc = 0x800D3944;
                return;
            }
            0x8011B684 => {
                p.cycles += 2;
                p.r[31] = 0x8011B68C;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x801551E8;
                return;
            }
            0x8011B68C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011B6F8 } else { 0x8011B69C };
            }
            0x8011B69C => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011B6A0;
            }
            0x8011B6A0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B6D0 } else { 0x8011B6B8 };
            }
            0x8011B6B8 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B90)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B6E4 } else { 0x8011B6D0 };
            }
            0x8011B6D0 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0xFFFF8B60)) as i16 as i32) as u32;
                p.r[31] = 0x8011B6E4;
                p.r[4] = 0u32 | 0x9;
                p.pc = 0x800D3304;
                return;
            }
            0x8011B6E4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011B6A0 } else { 0x8011B6F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011B6F8 => {
                p.cycles += 2;
                p.r[31] = 0x8011B700;
                p.pc = 0x800D3938;
                return;
            }
            0x8011B700 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B728 } else { 0x8011B70C };
            }
            0x8011B70C => {
                p.cycles += 2;
                p.r[31] = 0x8011B714;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D392C;
                return;
            }
            0x8011B714 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3F;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011B728;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011B728 => {
                p.cycles += 2;
                p.r[31] = 0x8011B730;
                p.pc = 0x800D34C0;
                return;
            }
            0x8011B730 => {
                p.cycles += 2;
                p.r[31] = 0x8011B738;
                p.pc = 0x800D34E8;
                return;
            }
            0x8011B738 => {
                p.cycles += 2;
                p.r[31] = 0x8011B740;
                p.pc = 0x801551E8;
                return;
            }
            0x8011B740 => {
                p.cycles += 2;
                p.r[31] = 0x8011B748;
                p.pc = 0x8010C160;
                return;
            }
            0x8011B748 => {
                p.cycles += 2;
                p.r[31] = 0x8011B750;
                p.pc = 0x8010CC54;
                return;
            }
            0x8011B750 => {
                p.cycles += 2;
                p.r[31] = 0x8011B758;
                p.pc = 0x8010DD30;
                return;
            }
            0x8011B758 => {
                p.cycles += 2;
                p.r[31] = 0x8011B760;
                p.pc = 0x8010DE54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b760(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B760 => {
                p.cycles += 2;
                p.r[31] = 0x8011B768;
                p.pc = 0x8010E040;
                return;
            }
            0x8011B768 => {
                p.cycles += 2;
                p.r[31] = 0x8011B770;
                p.pc = 0x8010F520;
                return;
            }
            0x8011B770 => {
                p.cycles += 2;
                p.r[31] = 0x8011B778;
                p.pc = 0x8010F9C0;
                return;
            }
            0x8011B778 => {
                p.cycles += 2;
                p.r[31] = 0x8011B780;
                p.pc = 0x801157D4;
                return;
            }
            0x8011B780 => {
                p.cycles += 2;
                p.r[31] = 0x8011B788;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011B788 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011B79C } else { 0x8011B794 };
            }
            0x8011B794 => {
                p.cycles += 2;
                p.r[31] = 0x8011B79C;
                p.pc = 0x801163B8;
                return;
            }
            0x8011B79C => {
                p.cycles += 2;
                p.r[31] = 0x8011B7A4;
                p.pc = 0x8011C3F8;
                return;
            }
            0x8011B7A4 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x8011B7D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011B894 } else { 0x8011B7E8 };
            }
            0x8011B7E8 => {
                p.cycles += 13;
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
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011B890 } else { 0x8011B81C };
            }
            0x8011B81C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B68)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B894 } else { 0x8011B834 };
            }
            0x8011B834 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8B95)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B894 } else { 0x8011B84C };
            }
            0x8011B84C => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8B84));
                                p.r[2] = if (p.r[2] as i32) < 4801 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011B890 } else { 0x8011B868 };
            }
            0x8011B868 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8B80)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011B884 } else { 0x8011B880 };
            }
            0x8011B880 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011B884;
            }
            0x8011B884 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011B894 } else { 0x8011B890 };
            }
            0x8011B890 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011B894;
            }
            0x8011B894 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8011B89C => {
                p.cycles += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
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
                p.pc = if b_taken { 0x8011B900 } else { 0x8011B8FC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011b8fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011B8FC => {
                p.cycles += 1;
                p.on_break(0x8011B8FC);
                return;
            }
            0x8011B900 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011B918 } else { 0x8011B90C };
            }
            0x8011B90C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8011B918 } else { 0x8011B914 };
            }
            0x8011B914 => {
                p.cycles += 1;
                p.on_break(0x8011B914);
                return;
            }
            0x8011B918 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011B9B8 } else { 0x8011B92C };
            }
            0x8011B92C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011BBBC } else { 0x8011B944 };
                if b_taken { return; }
            }
            0x8011B944 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011B964;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124718;
                return;
            }
            0x8011B964 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011B978;
                p.pc = 0x80114E10;
                return;
            }
            0x8011B978 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011B9A4 } else { 0x8011B990 };
            }
            0x8011B990 => {
                p.cycles += 5;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF820C);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011B9A4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8011B9A4 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), 0u32 as u8);
                p.pc = 0x8011BBBC;
                return;
            }
            0x8011B9B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011BA3C } else { 0x8011B9C0 };
            }
            0x8011B9C0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011BBBC } else { 0x8011B9D8 };
                if b_taken { return; }
            }
            0x8011B9D8 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011B9F8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80124718;
                return;
            }
            0x8011B9F8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011BA28 } else { 0x8011BA10 };
            }
            0x8011BA10 => {
                p.cycles += 5;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF820C);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011BA24;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8011BA24 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8011BA28;
            }
            0x8011BA28 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), p.r[2] as u8);
                p.pc = 0x8011BBBC;
                return;
            }
            0x8011BA3C => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8011BAC0 } else { 0x8011BA44 };
                if b_taken { return; }
            }
            0x8011BA44 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011BBBC } else { 0x8011BA5C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ba5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011BA5C => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00007C60)) as i8 as i32) as u32;
                p.r[31] = 0x8011BA7C;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80124718;
                return;
            }
            0x8011BA7C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00007C61)) as i8 as i32) as u32;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8011BAAC } else { 0x8011BA94 };
            }
            0x8011BA94 => {
                p.cycles += 5;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF820C);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011BAA8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8011BAA8 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x8011BAAC;
            }
            0x8011BAAC => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007C61), p.r[2] as u8);
                p.pc = 0x8011BBBC;
                return;
            }
            0x8011BAC0 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.pc = if b_taken { 0x8011BBBC } else { 0x8011BAC8 };
                if b_taken { return; }
            }
            0x8011BAC8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BAC)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011BBBC } else { 0x8011BAE0 };
                if b_taken { return; }
            }
            0x8011BAE0 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011BAF4;
                p.pc = 0x80114E88;
                return;
            }
            0x8011BAF4 => {
                p.cycles += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007B10);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BAC), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00000FA0), p.r[2] as u8);
                p.r[31] = 0x8011BB24;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8011BE10;
                return;
            }
            0x8011BB24 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005C0), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011BB90 } else { 0x8011BB3C };
            }
            0x8011BB3C => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x8011BB68 } else { 0x8011BB44 };
            }
            0x8011BB44 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00007BD0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8011BB60 } else { 0x8011BB58 };
            }
            0x8011BB58 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD2;
                p.pc = 0x8011BBB4;
                return;
            }
            0x8011BB60 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1A4;
                p.pc = 0x8011BBB4;
                return;
            }
            0x8011BB68 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BD0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011BB88 } else { 0x8011BB80 };
            }
            0x8011BB80 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD2;
                p.pc = 0x8011BBB4;
                return;
            }
            0x8011BB88 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1A4;
                p.pc = 0x8011BBB4;
                return;
            }
            0x8011BB90 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007BD0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011BBB0 } else { 0x8011BBA8 };
            }
            0x8011BBA8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD2;
                p.pc = 0x8011BBB4;
                return;
            }
            0x8011BBB0 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1A4;
                p.pc = 0x8011BBB4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

