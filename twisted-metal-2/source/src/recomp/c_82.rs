// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801544EC {
        if v_pc >= 0x80153210 && v_pc <= 0x8015332C { f_80153210(p); return; }
        if v_pc >= 0x80153334 && v_pc <= 0x801535DC { f_80153334(p); return; }
        if v_pc >= 0x801535E8 && v_pc <= 0x80153830 { f_801535e8(p); return; }
        if v_pc >= 0x8015387C && v_pc <= 0x80153B10 { f_8015387c(p); return; }
        if v_pc >= 0x80153B3C && v_pc <= 0x80153DFC { f_80153b3c(p); return; }
        if v_pc >= 0x80153E0C && v_pc <= 0x80153F50 { f_80153e0c(p); return; }
        if v_pc >= 0x80153F84 && v_pc <= 0x801541D8 { f_80153f84(p); return; }
        if v_pc >= 0x80154238 && v_pc <= 0x801544E8 { f_80154238(p); return; }
    } else {
        if v_pc >= 0x801544EC && v_pc <= 0x80154638 { f_801544ec(p); return; }
        if v_pc >= 0x80154644 && v_pc <= 0x801548B8 { f_80154644(p); return; }
        if v_pc >= 0x801548C4 && v_pc <= 0x80154AA0 { f_801548c4(p); return; }
        if v_pc >= 0x80154B60 && v_pc <= 0x80154DE4 { f_80154b60(p); return; }
        if v_pc >= 0x80154DF4 && v_pc <= 0x80155080 { f_80154df4(p); return; }
        if v_pc >= 0x80155088 && v_pc <= 0x801552A0 { f_80155088(p); return; }
        if v_pc >= 0x801552C0 && v_pc <= 0x80155434 { f_801552c0(p); return; }
        if v_pc >= 0x80155444 && v_pc <= 0x80155554 { f_80155444(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80153210(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80153210 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80153214;
            }
            0x80153214 => {
                p.cycles += 16;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[6] = p.r[7].wrapping_add(p.r[6]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[7]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x80153258 } else { 0x80153254 };
            }
            0x80153254 => {
                p.cycles += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                p.pc = 0x80153258;
            }
            0x80153258 => {
                p.cycles += 6;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000014));
                                p.r[21] = p.r[3].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[21] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x801532A8 } else { 0x80153270 };
            }
            0x80153270 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000018));
                p.pc = if b_taken { 0x801532C0 } else { 0x80153278 };
            }
            0x80153278 => {
                p.cycles += 4;
                                p.r[21] = p.r[5].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[21] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                p.pc = if b_taken { 0x801532A8 } else { 0x80153288 };
            }
            0x80153288 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x0000001C));
                p.pc = if b_taken { 0x801532C0 } else { 0x80153290 };
            }
            0x80153290 => {
                p.cycles += 4;
                                p.r[21] = p.r[6].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.pc = if b_taken { 0x801532A8 } else { 0x801532A0 };
            }
            0x801532A0 => {
                p.cycles += 2;
                p.pc = 0x801532C0;
            }
            0x801532A8 => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                let b_taken = (p.r[19] as i32) > 0;
                p.r[18] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x80153064 } else { 0x801532B8 };
                if b_taken { return; }
            }
            0x801532B8 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.pc = 0x801532C0;
            }
            0x801532C0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801527A4 } else { 0x801532C8 };
                if b_taken { return; }
            }
            0x801532C8 => {
                p.cycles += 2;
                p.r[31] = 0x801532D0;
                p.pc = 0x80152664;
                return;
            }
            0x801532D0 => {
                p.cycles += 2;
                p.pc = 0x801527A4;
                return;
            }
            0x801532D8 => {
                p.cycles += 5;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[20] = p.r[14].wrapping_sub(p.r[18]);
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80153304 } else { 0x801532EC };
            }
            0x801532EC => {
                p.cycles += 6;
                p.r[20] = 0u32.wrapping_sub(p.r[20]);
                p.r[11] = p.r[11] << (p.r[20] & 31);
                p.r[12] = p.r[12] << (p.r[20] & 31);
                p.r[13] = p.r[13] << (p.r[20] & 31);
                p.pc = 0x80153318;
            }
            0x80153304 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x80153318 } else { 0x8015330C };
            }
            0x8015330C => {
                p.cycles += 3;
                p.r[11] = ((p.r[11] as i32) >> (p.r[20] & 31)) as u32;
                p.r[12] = ((p.r[12] as i32) >> (p.r[20] & 31)) as u32;
                p.r[13] = ((p.r[13] as i32) >> (p.r[20] & 31)) as u32;
                p.pc = 0x80153318;
            }
            0x80153318 => {
                p.cycles += 5;
                p.r[14] = p.r[18].wrapping_add(0u32);
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000008);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[23]);
                p.r[10] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8015332C;
            }
            0x8015332C => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x801527A4 } else { 0x80153334 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153334(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80153334 => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80153340;
                p.pc = 0x80152664;
                return;
            }
            0x80153340 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x8015332C;
                return;
            }
            0x80153348 => {
                p.cycles += 17;
                p.r[31] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.w32(p.r[17].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[20] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[17].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000068));
                p.r[29] = p.r32(p.r[17].wrapping_add(0x0000006C));
                p.r[28] = p.r32(p.r[17].wrapping_add(0x00000070));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000074));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000050));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015338C => {
                p.cycles += 16;
                p.r[6] = (p.r16(p.r[5].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x801533D0 } else { 0x801533CC };
            }
            0x801533CC => {
                p.cycles += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                p.pc = 0x801533D0;
            }
            0x801533D0 => {
                p.cycles += 16;
                p.r[7] = (p.r16(p.r[5].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.op_mult(p.r[7], p.r[21]);
                p.r[7] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[7] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                let b_taken = (p.r[7] as i32) >= 0;
                p.pc = if b_taken { 0x80153414 } else { 0x80153410 };
            }
            0x80153410 => {
                p.cycles += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000FFF);
                p.pc = 0x80153414;
            }
            0x80153414 => {
                p.cycles += 16;
                p.r[20] = (p.r16(p.r[5].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.op_mult(p.r[20], p.r[21]);
                p.r[20] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[20] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[20] = p.r[20].wrapping_add(p.r[2]);
                let b_taken = (p.r[20] as i32) >= 0;
                p.pc = if b_taken { 0x80153458 } else { 0x80153454 };
            }
            0x80153454 => {
                p.cycles += 1;
                p.r[20] = p.r[20].wrapping_add(0x00000FFF);
                p.pc = 0x80153458;
            }
            0x80153458 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[20] = ((p.r[20] as i32) >> 12) as u32;
                p.pc = j_tgt;
                return;
            }
            0x80153460 => {
                p.cycles += 44;
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x0000282C);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002928);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002A14);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002FAC);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002ABC);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002B18);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000027A4);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000027A4);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000027A4);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00002F84);
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000027A4);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x00003048);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000032D8);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0x000027A4);
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153510 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.r[2] = if (p.r[19] as i32) < 5 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = if b_taken { 0x801536C0 } else { 0x80153560 };
                if b_taken { return; }
            }
            0x80153560 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0xB60B0000;
                p.pc = if b_taken { 0x801536C0 } else { 0x8015356C };
                if b_taken { return; }
            }
            0x8015356C => {
                p.cycles += 10;
                p.r[18] = p.r[18] | 0x60B7;
                p.r[3] = p.r[6] << 12;
                p.op_mult(p.r[3], p.r[18]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80153594;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x80153594 => {
                p.cycles += 10;
                p.r[4] = p.r[22] << 12;
                p.op_mult(p.r[4], p.r[18]);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x801535BC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801535BC => {
                p.cycles += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[3] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x801535D4 } else { 0x801535D0 };
            }
            0x801535D0 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x801535D4;
            }
            0x801535D4 => {
                p.cycles += 2;
                p.r[31] = 0x801535DC;
                p.r[20] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x8013F33C;
                return;
            }
            0x801535DC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801535E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801535e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801535E8 => {
                p.cycles += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[16] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x80153600 } else { 0x801535FC };
            }
            0x801535FC => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000FFF);
                p.pc = 0x80153600;
            }
            0x80153600 => {
                p.cycles += 10;
                p.r[4] = 0u32.wrapping_sub(p.r[22]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[18]);
                p.r[16] = ((p.r[16] as i32) >> 12) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[31] = 0x80153628;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x8013F260;
                return;
            }
            0x80153628 => {
                p.cycles += 38;
                p.r[6] = p.r[21] << 1;
                p.r[5] = p.r[6].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 1;
                p.r[4] = p.r[19] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_sub(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = 0u32.wrapping_sub(p.r[20]);
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x0000507C), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x0000507E), p.r[16] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00005080), p.r[2] as u16);
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x0000505C);
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r[23] << 4;
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = p.r[5].wrapping_add(0x00000006);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r[30] << 4;
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r[5].wrapping_add(0x0000000C);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[2] = p.r[8] << 4;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x801536C0;
            }
            0x801536C0 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801536F4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[21] as i32) < 5 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8015387C } else { 0x80153728 };
                if b_taken { return; }
            }
            0x80153728 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0xB60B0000;
                p.pc = if b_taken { 0x8015387C } else { 0x80153734 };
                if b_taken { return; }
            }
            0x80153734 => {
                p.cycles += 26;
                p.r[20] = p.r[20] | 0x60B7;
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[5] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[2] = p.r[3] << 1;
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[22] << 2;
                p.r[2] = p.r[7] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005008), p.r[18]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x0000500C), 0u32);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005010), p.r[5]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[19] = p.r[2].wrapping_sub(p.r[4]);
                p.r[31] = 0x8015379C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8015379C => {
                p.cycles += 10;
                p.r[4] = p.r[18] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x801537C4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801537C4 => {
                p.cycles += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[3] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x801537DC } else { 0x801537D8 };
            }
            0x801537D8 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x801537DC;
            }
            0x801537DC => {
                p.cycles += 2;
                p.r[31] = 0x801537E4;
                p.r[19] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x8013F33C;
                return;
            }
            0x801537E4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801537F0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801537F0 => {
                p.cycles += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[16] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x80153808 } else { 0x80153804 };
            }
            0x80153804 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000FFF);
                p.pc = 0x80153808;
            }
            0x80153808 => {
                p.cycles += 10;
                p.r[4] = 0u32.wrapping_sub(p.r[18]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[16] = ((p.r[16] as i32) >> 12) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[31] = 0x80153830;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x8013F260;
                return;
            }
            0x80153830 => {
                p.cycles += 19;
                p.r[4] = p.r[22] << 1;
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = 0u32.wrapping_sub(p.r[19]);
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000507C), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000507E), p.r[16] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00005080), p.r[2] as u16);
                p.pc = 0x8015387C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015387c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015387C => {
                p.cycles += 11;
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
            0x801538A8 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015395C } else { 0x801538B8 };
            }
            0x801538B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[5] << 1;
                p.pc = if b_taken { 0x8015395C } else { 0x801538C4 };
            }
            0x801538C4 => {
                p.cycles += 38;
                p.r[3] = p.r[6].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[8] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x0000502C), p.r[2]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005030), p.r[2]);
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005034), p.r[2]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x0000505C);
                p.r[2] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[8] << 4;
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[2] = p.r[5].wrapping_add(0x00000006);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[7] << 4;
                p.r[5] = p.r[5].wrapping_add(0x0000000C);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[2] = p.r[9] << 4;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x8015395C;
            }
            0x8015395C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153964 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x801539D4 } else { 0x80153970 };
            }
            0x80153970 => {
                p.cycles += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[6] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[7] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005050), p.r[5]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005054), p.r[4]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005058), p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00004FFC), p.r[5]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005000), p.r[4]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005004), p.r[3]);
                p.pc = 0x801539D4;
            }
            0x801539D4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801539DC => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00004FFC), p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005000), p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005004), p.r[2]);
                p.r[2] = 0u32 | 0xAA;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005010), p.r[2]);
                p.r[2] = 0u32 | 0x1E;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005008), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC4);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x0000501C), p.r[2]);
                p.r[2] = 0u32 | 0xF;
                p.r[3] = 0u32 | 0x3C;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005014), p.r[2]);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005020), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.r[4] = 0u32 | 0x80;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x0000502C), p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005030), p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005034), p.r[2]);
                p.r[2] = 0u32 | 0x4B;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005038), p.r[4]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005048), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x0000500C), 0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005018), 0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005028), p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005024), 0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x0000503C), p.r[2]);
                p.pc = 0x80153A9C;
            }
            0x80153A9C => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005040), p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005044), p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x0000504C), p.r[3]);
                p.r[31] = 0x80153ABC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80153D10;
                return;
            }
            0x80153ABC => {
                p.cycles += 2;
                p.r[31] = 0x80153AC4;
                p.pc = 0x80153AE4;
                return;
            }
            0x80153AC4 => {
                p.cycles += 2;
                p.r[31] = 0x80153ACC;
                p.pc = 0x80153BA0;
                return;
            }
            0x80153ACC => {
                p.cycles += 2;
                p.r[31] = 0x80153AD4;
                p.pc = 0x80153C68;
                return;
            }
            0x80153AD4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153AE4 => {
                p.cycles += 11;
                p.r[5] = 0x801A0000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00004FFC)) as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.r16(p.r[6].wrapping_add(0x00005000)) as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.r16(p.r[7].wrapping_add(0x00005004)) as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[4] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80153B10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x80153964;
                return;
            }
            0x80153B10 => {
                p.cycles += 11;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005010));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005008));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B3C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80153510;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153b3c(p: &mut Psx) {
    match p.pc {
            0x80153B3C => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x0000501C));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005014));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B64;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80153510;
                return;
            }
            0x80153B64 => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005028));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005020));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B8C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80153510;
                return;
            }
            0x80153B8C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153BA0 => {
                p.cycles += 12;
                p.r[5] = 0x801A0000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00004FFC)) as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.r16(p.r[6].wrapping_add(0x00005000)) as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.r16(p.r[7].wrapping_add(0x00005004)) as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[4] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80153BD0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x80153964;
                return;
            }
            0x80153BD0 => {
                p.cycles += 12;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005010));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005008));
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32 | 0x64;
                p.r[16] = 0u32 | 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C00;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80153510;
                return;
            }
            0x80153C00 => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x0000501C));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005014));
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80153510;
                return;
            }
            0x80153C28 => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005028));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005020));
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C50;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80153510;
                return;
            }
            0x80153C50 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153C68 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0x100;
                p.r[6] = 0u32 | 0x100;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80153C84;
                p.r[7] = 0u32 | 0x100;
                p.pc = 0x80153964;
                return;
            }
            0x80153C84 => {
                p.cycles += 11;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005010));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005008));
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x100;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80153CB0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80153510;
                return;
            }
            0x80153CB0 => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x0000501C));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005014));
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153CD8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80153510;
                return;
            }
            0x80153CD8 => {
                p.cycles += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005028));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005020));
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153D00;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80153510;
                return;
            }
            0x80153D00 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153D10 => {
                p.cycles += 11;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[5] = 0x801A0000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00004FFC)) as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.r16(p.r[6].wrapping_add(0x00005000)) as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.r16(p.r[7].wrapping_add(0x00005004)) as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80153D3C;
                p.pc = 0x80153964;
                return;
            }
            0x80153D3C => {
                p.cycles += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005010));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005008));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x0000502C)) as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00005030)) as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.r16(p.r[8].wrapping_add(0x00005034)) as i16 as i32) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153D7C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x80153510;
                return;
            }
            0x80153D7C => {
                p.cycles += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x0000501C));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005014));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00005038)) as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x0000503C)) as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.r16(p.r[8].wrapping_add(0x00005040)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153DBC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x80153510;
                return;
            }
            0x80153DBC => {
                p.cycles += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00005028));
                p.r[7] = 0x801A0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00005020));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00005044)) as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00005048)) as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.r16(p.r[8].wrapping_add(0x0000504C)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153DFC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x80153510;
                return;
            }
            0x80153DFC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80153e0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80153E0C => {
                p.cycles += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004FFC);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153E1C => {
                p.cycles += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153E2C => {
                p.cycles += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x0000502C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153E3C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80153E58 } else { 0x80153E48 };
            }
            0x80153E48 => {
                p.cycles += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005050);
                p.pc = 0x80153E74;
            }
            0x80153E58 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005050);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80153E74;
            }
            0x80153E74 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153E7C => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x7;
                p.pc = 0x80153E84;
            }
            0x80153E84 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[5] = p.r[4] & 0x80;
                p.pc = if b_taken { 0x80153E9C } else { 0x80153E8C };
            }
            0x80153E8C => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002BD0), p.r[6] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x80153EF4;
            }
            0x80153E9C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002BD0), 0u32 as u8);
                p.r[3] = p.r[4] << 1;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.pc = if b_taken { 0x80153EF0 } else { 0x80153EB4 };
            }
            0x80153EB4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[5];
                p.pc = if b_taken { 0x80153EF0 } else { 0x80153EBC };
            }
            0x80153EBC => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002BD0)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002BD0), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002BD0)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.pc = if b_taken { 0x80153EB4 } else { 0x80153EF0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80153EF0 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x80153EF4;
            }
            0x80153EF4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 256 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80153E84 } else { 0x80153F00 };
                if p.cycles >= p.next_event { return; }
            }
            0x80153F00 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.pc = 0x80153F08;
            }
            0x80153F08 => {
                p.cycles += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001CC0), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFFB950), p.r[2] as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.pc = if b_taken { 0x80153F48 } else { 0x80153F38 };
            }
            0x80153F38 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001CC0), p.r[5] as u8);
                p.pc = 0x80153F84;
                return;
            }
            0x80153F48 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80153F84 } else { 0x80153F50 };
                if b_taken { return; }
            }
            0x80153F50 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001CC0), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.pc = if b_taken { 0x80153F48 } else { 0x80153F84 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153f84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80153F84 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80153FCC } else { 0x80153F8C };
            }
            0x80153F8C => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0x80;
                p.pc = 0x80153F90;
            }
            0x80153F90 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80153FCC } else { 0x80153F98 };
            }
            0x80153F98 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFB950)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFFB950), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFB950)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.pc = if b_taken { 0x80153F90 } else { 0x80153FCC };
                if p.cycles >= p.next_event { return; }
            }
            0x80153FCC => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 256 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80153F08 } else { 0x80153FDC };
                if b_taken { return; }
            }
            0x80153FDC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80153FE4 => {
                p.cycles += 22;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80154040 } else { 0x8015403C };
            }
            0x8015403C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x80154040;
            }
            0x80154040 => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801540A4 } else { 0x801540A0 };
            }
            0x801540A0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x801540A4;
            }
            0x801540A4 => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80154108 } else { 0x80154104 };
            }
            0x80154104 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x80154108;
            }
            0x80154108 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80154118 => {
                p.cycles += 22;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80154174 } else { 0x80154170 };
            }
            0x80154170 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x80154174;
            }
            0x80154174 => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801541D8 } else { 0x801541D4 };
            }
            0x801541D4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x801541D8;
            }
            0x801541D8 => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8015423C } else { 0x80154238 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154238(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80154238 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x8015423C;
            }
            0x8015423C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015424C => {
                p.cycles += 22;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801542A8 } else { 0x801542A4 };
            }
            0x801542A4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x801542A8;
            }
            0x801542A8 => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8015430C } else { 0x80154308 };
            }
            0x80154308 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x8015430C;
            }
            0x8015430C => {
                p.cycles += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80154370 } else { 0x8015436C };
            }
            0x8015436C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x80154370;
            }
            0x80154370 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80154380 => {
                p.cycles += 28;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801543F4 } else { 0x801543F0 };
            }
            0x801543F0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x801543F4;
            }
            0x801543F4 => {
                p.cycles += 30;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80154470 } else { 0x8015446C };
            }
            0x8015446C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x80154470;
            }
            0x80154470 => {
                p.cycles += 30;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801544EC } else { 0x801544E8 };
                if b_taken { return; }
            }
            0x801544E8 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x801544EC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801544ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801544EC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801544FC => {
                p.cycles += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.lo;
                p.r[31] = 0x80154564;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x80154564 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) <= 0;
                p.pc = if b_taken { 0x80154638 } else { 0x80154570 };
            }
            0x80154570 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015458C } else { 0x80154588 };
            }
            0x80154588 => {
                p.cycles += 1;
                p.on_break(0x80154588);
                return;
            }
            0x8015458C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801545A4 } else { 0x80154598 };
            }
            0x80154598 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801545A4 } else { 0x801545A0 };
            }
            0x801545A0 => {
                p.cycles += 1;
                p.on_break(0x801545A0);
                return;
            }
            0x801545A4 => {
                p.cycles += 9;
                p.r[2] = p.lo;
                                p.w32(p.r[17].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801545CC } else { 0x801545C8 };
            }
            0x801545C8 => {
                p.cycles += 1;
                p.on_break(0x801545C8);
                return;
            }
            0x801545CC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801545E4 } else { 0x801545D8 };
            }
            0x801545D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801545E4 } else { 0x801545E0 };
            }
            0x801545E0 => {
                p.cycles += 1;
                p.on_break(0x801545E0);
                return;
            }
            0x801545E4 => {
                p.cycles += 9;
                p.r[2] = p.lo;
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015460C } else { 0x80154608 };
            }
            0x80154608 => {
                p.cycles += 1;
                p.on_break(0x80154608);
                return;
            }
            0x8015460C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80154624 } else { 0x80154618 };
            }
            0x80154618 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80154624 } else { 0x80154620 };
            }
            0x80154620 => {
                p.cycles += 1;
                p.on_break(0x80154620);
                return;
            }
            0x80154624 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x80154644;
                return;
            }
            0x80154638 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80154644;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154644(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80154644 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015465C => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80154684 } else { 0x80154668 };
            }
            0x80154668 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80154668 } else { 0x80154684 };
                if p.cycles >= p.next_event { return; }
            }
            0x80154684 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80154690 => {
                p.cycles += 22;
                p.r[8] = 0x1F800000;
                p.w32(p.r[8].wrapping_add(0x00000000), p.r[16]);
                p.w32(p.r[8].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[18]);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[19]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[20]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[21]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[22]);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[23]);
                p.w32(p.r[8].wrapping_add(0x00000020), p.r[24]);
                p.w32(p.r[8].wrapping_add(0x00000024), p.r[25]);
                p.w32(p.r[8].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[8].wrapping_add(0x0000002C), p.r[30]);
                p.w32(p.r[8].wrapping_add(0x00000030), p.r[28]);
                p.w32(p.r[8].wrapping_add(0x00000034), p.r[29]);
                p.w32(p.r[8].wrapping_add(0x00000040), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x0000004C), p.r[5]);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[9] = 0x1F800000;
                p.w32(p.r[8].wrapping_add(0x0000003C), p.r[17]);
                p.r[9] = p.r[9] | 0xA4;
                p.w32(p.r[8].wrapping_add(0x00000048), 0u32);
                p.pc = 0x801546E8;
            }
            0x801546E8 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.w32(p.r[8].wrapping_add(0x00000050), p.r[6]);
                p.pc = if b_taken { 0x80154DF4 } else { 0x801546F0 };
                if b_taken { return; }
            }
            0x801546F0 => {
                p.cycles += 25;
                p.r[16] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[21] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[17] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[18] = 0u32 | 0x3;
                p.w32(p.r[8].wrapping_add(0x00000044), p.r[17]);
                p.r[19] = p.r[17] >> 22;
                p.r[20] = p.r[17] >> 16;
                p.r[20] = p.r[20] & 0x7;
                p.r[11] = p.r[19] & 0x3;
                p.r[11] = p.r[11] << 2;
                p.r[10] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r[21].wrapping_add(0x00000008);
                p.r[13] = p.r[12].wrapping_add(p.r[11]);
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[14] = p.r[13].wrapping_add(p.r[11]);
                p.r[24] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[22] = p.r[10] << 2;
                p.r[25] = p.r[24].wrapping_add(p.r[22]);
                p.r[7] = p.r[25].wrapping_add(p.r[22]);
                p.r[17] = p.r32(p.r[8].wrapping_add(0x0000003C));
                p.r[19] = p.r[7].wrapping_add(0x000000A0);
                p.r[19] = if p.r[17] < p.r[19] { 1 } else { 0 };
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x80154DF4 } else { 0x80154754 };
                if b_taken { return; }
            }
            0x80154754 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[20];
                p.pc = if b_taken { 0x801549A4 } else { 0x8015475C };
                if b_taken { return; }
            }
            0x8015475C => {
                p.cycles += 31;
                p.r[21] = 0u32 | 0xC;
                p.w32(p.r[8].wrapping_add(0x00000058), p.r[21]);
                p.r[21] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[4] = p.r[21] >> 16;
                p.r[17] = p.r[21] & 0xFFFF;
                p.r[19] = p.r[22] >> 16;
                p.r[2] = p.r[22] & 0xFFFF;
                p.r[20] = p.r[23] >> 16;
                p.r[3] = p.r[23] & 0xFFFF;
                p.r[5] = p.r[17].wrapping_add(p.r[2]);
                p.r[18] = p.r[4].wrapping_add(p.r[19]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[18] = ((p.r[18] as i32) >> 1) as u32;
                p.r[18] = p.r[18] << 16;
                p.r[18] = p.r[18] | p.r[5];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[19] = p.r[19].wrapping_add(p.r[20]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[19] = ((p.r[19] as i32) >> 1) as u32;
                p.r[19] = p.r[19] << 16;
                p.r[19] = p.r[19] | p.r[2];
                p.r[17] = p.r[3].wrapping_add(p.r[17]);
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[17] = ((p.r[17] as i32) >> 1) as u32;
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[20] = p.r[4] | p.r[17];
                p.r[31] = 0x801547D8;
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x80154E30;
                return;
            }
            0x801547D8 => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x80154894 } else { 0x801547EC };
            }
            0x801547EC => {
                p.cycles += 42;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[13] = p.r[13].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000004);
                p.r[21] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[17] = p.r[21] & 0xFF;
                p.r[2] = p.r[22] & 0xFF;
                p.r[3] = p.r[23] & 0xFF;
                p.r[4] = p.r[21] & 0xFFFF;
                p.r[19] = p.r[22] & 0xFFFF;
                p.r[20] = p.r[23] & 0xFFFF;
                p.r[4] = p.r[4] >> 8;
                p.r[19] = p.r[19] >> 8;
                p.r[20] = p.r[20] >> 8;
                p.r[5] = p.r[17].wrapping_add(p.r[2]);
                p.r[18] = p.r[4].wrapping_add(p.r[19]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[18] = ((p.r[18] as i32) >> 1) as u32;
                p.r[18] = p.r[18] << 8;
                p.r[18] = p.r[18] | p.r[5];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[19] = p.r[19].wrapping_add(p.r[20]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[19] = ((p.r[19] as i32) >> 1) as u32;
                p.r[19] = p.r[19] << 8;
                p.r[19] = p.r[19] | p.r[2];
                p.r[17] = p.r[3].wrapping_add(p.r[17]);
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[17] = ((p.r[17] as i32) >> 1) as u32;
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[4] = p.r[4] << 8;
                p.r[20] = p.r[4] | p.r[17];
                p.r[17] = (p.r16(p.r[12].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[13].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[17] = p.r[17] << 16;
                p.w32(p.r[8].wrapping_add(0x00000054), p.r[3]);
                p.r[3] = p.r[3] << 16;
                p.r[19] = p.r[19] | p.r[17];
                p.r[20] = p.r[20] | p.r[3];
                p.r[31] = 0x80154894;
                p.r[2] = 0u32 | 0xC;
                p.pc = 0x80154E30;
                return;
            }
            0x80154894 => {
                p.cycles += 9;
                p.r[17] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[20] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18] >> 19;
                p.r[12] = p.r[17].wrapping_add(0x00000004);
                p.r[21] = if p.r[20] < 0x00000002 { 1 } else { 0 };
                p.r[13] = p.r[12].wrapping_add(p.r[11]);
                let b_taken = p.r[21] == 0u32;
                p.r[18] = p.r[18] & 0x7;
                p.pc = if b_taken { 0x801548C4 } else { 0x801548B8 };
                if b_taken { return; }
            }
            0x801548B8 => {
                p.cycles += 3;
                p.r[18] = if p.r[18] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80154DB0 } else { 0x801548C4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801548c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801548C4 => {
                p.cycles += 48;
                p.r[14] = p.r[13].wrapping_add(p.r[11]);
                p.r[21] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[4] = p.r[21] & 0xFF;
                p.r[17] = p.r[21] >> 8;
                p.r[17] = p.r[17] & 0xFF;
                p.r[2] = p.r[21] >> 16;
                p.r[2] = p.r[2] & 0xFF;
                p.r[19] = p.r[22] & 0xFF;
                p.r[3] = p.r[22] >> 8;
                p.r[3] = p.r[3] & 0xFF;
                p.r[6] = p.r[22] >> 16;
                p.r[6] = p.r[6] & 0xFF;
                p.r[20] = p.r[23] & 0xFF;
                p.r[30] = p.r[23] >> 8;
                p.r[30] = p.r[30] & 0xFF;
                p.r[29] = p.r[23] >> 16;
                p.r[29] = p.r[29] & 0xFF;
                p.r[18] = p.r[4].wrapping_add(p.r[19]);
                p.r[5] = p.r[17].wrapping_add(p.r[3]);
                p.r[18] = ((p.r[18] as i32) >> 1) as u32;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 8;
                p.r[18] = p.r[18] | p.r[5];
                p.r[5] = p.r[2].wrapping_add(p.r[6]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[18] = p.r[18] | p.r[5];
                p.r[19] = p.r[19].wrapping_add(p.r[20]);
                p.r[5] = p.r[3].wrapping_add(p.r[30]);
                p.r[19] = ((p.r[19] as i32) >> 1) as u32;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 8;
                p.r[19] = p.r[19] | p.r[5];
                p.r[5] = p.r[6].wrapping_add(p.r[29]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[19] = p.r[19] | p.r[5];
                p.r[5] = p.r[23] >> 24;
                p.r[5] = p.r[5] << 24;
                p.r[19] = p.r[19] | p.r[5];
                p.r[20] = p.r[20].wrapping_add(p.r[4]);
                p.r[5] = p.r[30].wrapping_add(p.r[17]);
                p.r[20] = ((p.r[20] as i32) >> 1) as u32;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 8;
                p.r[20] = p.r[20] | p.r[5];
                p.pc = 0x80154984;
            }
            0x80154984 => {
                p.cycles += 6;
                p.r[5] = p.r[29].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[20] = p.r[20] | p.r[5];
                p.r[31] = 0x8015499C;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x80154E30;
                return;
            }
            0x8015499C => {
                p.cycles += 2;
                p.pc = 0x80154DC4;
                return;
            }
            0x801549A4 => {
                p.cycles += 48;
                p.r[15] = p.r[14].wrapping_add(p.r[11]);
                p.r[21] = 0u32 | 0x10;
                p.w32(p.r[8].wrapping_add(0x00000058), p.r[21]);
                p.r[17] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[18] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[19] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[15].wrapping_add(0x00000000));
                p.r[22] = p.r[17] >> 16;
                p.r[21] = p.r[17] & 0xFFFF;
                p.r[2] = p.r[18] >> 16;
                p.r[23] = p.r[18] & 0xFFFF;
                p.r[4] = p.r[19] >> 16;
                p.r[3] = p.r[19] & 0xFFFF;
                p.r[6] = p.r[20] >> 16;
                p.r[5] = p.r[20] & 0xFFFF;
                p.r[29] = p.r[21].wrapping_add(p.r[3]);
                p.r[30] = p.r[22].wrapping_add(p.r[4]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 16;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000078), p.r[30]);
                p.r[29] = p.r[23].wrapping_add(p.r[21]);
                p.r[30] = p.r[2].wrapping_add(p.r[22]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 16;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x0000007C), p.r[30]);
                p.r[29] = p.r[23].wrapping_add(p.r[5]);
                p.r[30] = p.r[2].wrapping_add(p.r[6]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 16;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000080), p.r[30]);
                p.r[29] = p.r[5].wrapping_add(p.r[3]);
                p.r[30] = p.r[6].wrapping_add(p.r[4]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 16;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000084), p.r[30]);
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[23] = p.r[21] >> 16;
                p.r[2] = p.r[21] & 0xFFFF;
                p.r[3] = p.r[22] >> 16;
                p.pc = 0x80154A64;
            }
            0x80154A64 => {
                p.cycles += 10;
                p.r[4] = p.r[22] & 0xFFFF;
                p.r[5] = p.r[2].wrapping_add(p.r[4]);
                p.r[6] = p.r[23].wrapping_add(p.r[3]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = p.r[5] | p.r[6];
                p.w32(p.r[8].wrapping_add(0x00000088), p.r[6]);
                p.r[31] = 0x80154A8C;
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x80155088;
                return;
            }
            0x80154A8C => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x80154BD4 } else { 0x80154AA0 };
                if b_taken { return; }
            }
            0x80154AA0 => {
                p.cycles += 48;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[13] = p.r[13].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000004);
                p.r[15] = p.r[15].wrapping_add(0x00000004);
                p.r[17] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[18] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[19] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[15].wrapping_add(0x00000000));
                p.r[21] = p.r[17] & 0xFF;
                p.r[23] = p.r[18] & 0xFF;
                p.r[3] = p.r[19] & 0xFF;
                p.r[5] = p.r[20] & 0xFF;
                p.r[22] = p.r[17] & 0xFFFF;
                p.r[2] = p.r[18] & 0xFFFF;
                p.r[4] = p.r[19] & 0xFFFF;
                p.r[6] = p.r[20] & 0xFFFF;
                p.r[22] = p.r[22] >> 8;
                p.r[2] = p.r[2] >> 8;
                p.r[4] = p.r[4] >> 8;
                p.r[6] = p.r[6] >> 8;
                p.r[29] = p.r[21].wrapping_add(p.r[3]);
                p.r[30] = p.r[22].wrapping_add(p.r[4]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000078), p.r[30]);
                p.r[29] = p.r[23].wrapping_add(p.r[21]);
                p.r[30] = p.r[2].wrapping_add(p.r[22]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x0000007C), p.r[30]);
                p.r[29] = p.r[23].wrapping_add(p.r[5]);
                p.r[30] = p.r[2].wrapping_add(p.r[6]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000080), p.r[30]);
                p.r[29] = p.r[5].wrapping_add(p.r[3]);
                p.r[30] = p.r[6].wrapping_add(p.r[4]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000084), p.r[30]);
                p.pc = 0x80154B60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154b60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80154B60 => {
                p.cycles += 24;
                p.r[29] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[30] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[21] = p.r[29] & 0xFF;
                p.r[22] = p.r[30] & 0xFF;
                p.r[23] = p.r[29] & 0xFFFF;
                p.r[2] = p.r[30] & 0xFFFF;
                p.r[23] = p.r[23] >> 8;
                p.r[2] = p.r[2] >> 8;
                p.r[29] = p.r[21].wrapping_add(p.r[22]);
                p.r[30] = p.r[23].wrapping_add(p.r[2]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.w32(p.r[8].wrapping_add(0x00000088), p.r[30]);
                p.r[22] = (p.r16(p.r[13].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[21] = (p.r16(p.r[12].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.w32(p.r[8].wrapping_add(0x00000054), p.r[22]);
                p.w16(p.r[8].wrapping_add(0x0000007A), p.r[21] as u16);
                p.w16(p.r[8].wrapping_add(0x0000008A), p.r[22] as u16);
                p.w16(p.r[8].wrapping_add(0x0000007E), p.r[22] as u16);
                p.w16(p.r[8].wrapping_add(0x00000082), p.r[22] as u16);
                p.r[31] = 0x80154BC0;
                p.r[2] = 0u32 | 0xC;
                p.pc = 0x80155088;
                return;
            }
            0x80154BC0 => {
                p.cycles += 5;
                p.r[21] = (p.r16(p.r[12].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[5] = p.r[25].wrapping_add(0x0000000C);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[21] as u16);
                p.r[5] = p.r[7].wrapping_add(0x0000000C);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[21] as u16);
                p.pc = 0x80154BD4;
            }
            0x80154BD4 => {
                p.cycles += 9;
                p.r[17] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[20] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18] >> 19;
                p.r[12] = p.r[17].wrapping_add(0x00000004);
                p.r[21] = if p.r[20] < 0x00000002 { 1 } else { 0 };
                p.r[13] = p.r[12].wrapping_add(p.r[11]);
                let b_taken = p.r[21] == 0u32;
                p.r[18] = p.r[18] & 0x7;
                p.pc = if b_taken { 0x80154C04 } else { 0x80154BF8 };
            }
            0x80154BF8 => {
                p.cycles += 3;
                p.r[18] = if p.r[18] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80154DB0 } else { 0x80154C04 };
            }
            0x80154C04 => {
                p.cycles += 48;
                p.r[14] = p.r[13].wrapping_add(p.r[11]);
                p.r[15] = p.r[14].wrapping_add(p.r[11]);
                p.r[17] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[18] = p.r32(p.r[13].wrapping_add(0x00000000));
                p.r[19] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[21] = p.r[17] & 0xFF;
                p.r[22] = p.r[17] >> 8;
                p.r[22] = p.r[22] & 0xFF;
                p.r[28] = p.r[17] >> 16;
                p.r[28] = p.r[28] & 0xFF;
                p.r[2] = p.r[18] & 0xFF;
                p.r[3] = p.r[18] >> 8;
                p.r[3] = p.r[3] & 0xFF;
                p.r[4] = p.r[18] >> 16;
                p.r[4] = p.r[4] & 0xFF;
                p.r[5] = p.r[19] & 0xFF;
                p.r[6] = p.r[19] >> 8;
                p.r[6] = p.r[6] & 0xFF;
                p.r[23] = p.r[19] >> 16;
                p.r[23] = p.r[23] & 0xFF;
                p.r[29] = p.r[21].wrapping_add(p.r[5]);
                p.r[30] = p.r[22].wrapping_add(p.r[6]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.r[29] = p.r[28].wrapping_add(p.r[23]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[29] = p.r[29] << 16;
                p.r[29] = p.r[30] | p.r[29];
                p.r[30] = p.r[17] >> 24;
                p.r[30] = p.r[30] << 24;
                p.r[29] = p.r[30] | p.r[29];
                p.w32(p.r[8].wrapping_add(0x00000078), p.r[29]);
                p.r[29] = p.r[2].wrapping_add(p.r[21]);
                p.r[30] = p.r[3].wrapping_add(p.r[22]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.r[29] = p.r[4].wrapping_add(p.r[28]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[29] = p.r[29] << 16;
                p.r[29] = p.r[30] | p.r[29];
                p.r[30] = p.r[17] >> 24;
                p.r[30] = p.r[30] << 24;
                p.r[29] = p.r[30] | p.r[29];
                p.w32(p.r[8].wrapping_add(0x0000007C), p.r[29]);
                p.pc = 0x80154CC4;
            }
            0x80154CC4 => {
                p.cycles += 57;
                p.r[20] = p.r32(p.r[15].wrapping_add(0x00000000));
                                p.r[21] = p.r[20] & 0xFF;
                p.r[22] = p.r[20] >> 8;
                p.r[22] = p.r[22] & 0xFF;
                p.r[28] = p.r[20] >> 16;
                p.r[28] = p.r[28] & 0xFF;
                p.r[29] = p.r[2].wrapping_add(p.r[21]);
                p.r[30] = p.r[3].wrapping_add(p.r[22]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.r[29] = p.r[4].wrapping_add(p.r[23]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[29] = p.r[29] << 16;
                p.r[29] = p.r[30] | p.r[29];
                p.w32(p.r[8].wrapping_add(0x00000080), p.r[29]);
                p.r[29] = p.r[21].wrapping_add(p.r[5]);
                p.r[30] = p.r[22].wrapping_add(p.r[6]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.r[29] = p.r[28].wrapping_add(p.r[4]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[29] = p.r[29] << 16;
                p.r[29] = p.r[30] | p.r[29];
                p.w32(p.r[8].wrapping_add(0x00000084), p.r[29]);
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[23] = p.r[21] & 0xFF;
                p.r[2] = p.r[21] >> 8;
                p.r[2] = p.r[2] & 0xFF;
                p.r[3] = p.r[21] >> 16;
                p.r[3] = p.r[3] & 0xFF;
                p.r[4] = p.r[22] & 0xFF;
                p.r[5] = p.r[22] >> 8;
                p.r[5] = p.r[5] & 0xFF;
                p.r[6] = p.r[22] >> 16;
                p.r[6] = p.r[6] & 0xFF;
                p.r[29] = p.r[23].wrapping_add(p.r[4]);
                p.r[30] = p.r[2].wrapping_add(p.r[5]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[30] = ((p.r[30] as i32) >> 1) as u32;
                p.r[30] = p.r[30] << 8;
                p.r[30] = p.r[29] | p.r[30];
                p.r[29] = p.r[3].wrapping_add(p.r[6]);
                p.r[29] = ((p.r[29] as i32) >> 1) as u32;
                p.r[29] = p.r[29] << 16;
                p.r[29] = p.r[30] | p.r[29];
                p.r[30] = p.r[17] >> 24;
                p.r[30] = p.r[30] << 24;
                p.r[29] = p.r[30] | p.r[29];
                p.w32(p.r[8].wrapping_add(0x00000088), p.r[29]);
                p.r[31] = 0x80154DA8;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x80155088;
                return;
            }
            0x80154DA8 => {
                p.cycles += 2;
                p.pc = 0x80154DC4;
            }
            0x80154DB0 => {
                p.cycles += 5;
                p.r[21] = p.r32(p.r[12].wrapping_add(0x00000000));
                                p.w32(p.r[24].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[25].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[21]);
                p.pc = 0x80154DC4;
            }
            0x80154DC4 => {
                p.cycles += 2;
                p.r[31] = 0x80154DCC;
                p.pc = 0x80154E84;
                return;
            }
            0x80154DCC => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000048));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000050));
                p.r[18] = 0u32 | 0x46;
                let b_taken = p.r[17] != p.r[18];
                p.r[9] = p.r[9].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80154DE4 } else { 0x80154DE0 };
            }
            0x80154DE0 => {
                p.cycles += 1;
                p.r[9] = p.r32(p.r[8].wrapping_add(0x0000004C));
                p.pc = 0x80154DE4;
            }
            0x80154DE4 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[8].wrapping_add(0x00000048), p.r[17]);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801546E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154df4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80154DF4 => {
                p.cycles += 15;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000000));
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000014));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[24] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[25] = p.r32(p.r[8].wrapping_add(0x00000024));
                p.r[31] = p.r32(p.r[8].wrapping_add(0x00000028));
                p.r[30] = p.r32(p.r[8].wrapping_add(0x0000002C));
                p.r[28] = p.r32(p.r[8].wrapping_add(0x00000030));
                let j_tgt = p.r[31];
                p.r[29] = p.r32(p.r[8].wrapping_add(0x00000034));
                p.pc = j_tgt;
                return;
            }
            0x80154E30 => {
                p.cycles += 21;
                p.r[17] = p.r[24].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[22]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[18]);
                p.r[17] = p.r[25].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[20]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[23]);
                p.r[17] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[20]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[18]);
                p.w32(p.r[13].wrapping_add(0x00000000), p.r[20]);
                let j_tgt = p.r[31];
                p.w32(p.r[14].wrapping_add(0x00000000), p.r[18]);
                p.pc = j_tgt;
                return;
            }
            0x80154E84 => {
                p.cycles += 6;
                p.r[19] = (p.r8(p.r[16].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[17] = (p.r16(p.r[9].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[18] = p.r[17].wrapping_add(0u32);
                let b_taken = (p.r[19] as i32) < 0;
                p.pc = if b_taken { 0x80154EA4 } else { 0x80154E9C };
            }
            0x80154E9C => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.pc = if b_taken { 0x80154FFC } else { 0x80154EA4 };
            }
            0x80154EA4 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.pc = if b_taken { 0x80154EB0 } else { 0x80154EAC };
            }
            0x80154EAC => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[17]);
                p.pc = 0x80154EB0;
            }
            0x80154EB0 => {
                p.cycles += 48;
                p.r[21] = p.r[10] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[21]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[21]);
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[22]);
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[23]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[18] = p.r[18] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[4] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[20]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                p.r[4] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[10] = p.r[10].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[24].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[24].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[24]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[25].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[25].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[25]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[7]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                let b_taken = (p.r[17] as i32) >= 0;
                p.pc = if b_taken { 0x80154F80 } else { 0x80154F70 };
            }
            0x80154F70 => {
                p.cycles += 4;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000074));
                p.pc = 0x80154F8C;
            }
            0x80154F80 => {
                p.cycles += 3;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.pc = 0x80154F8C;
            }
            0x80154F8C => {
                p.cycles += 5;
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[21]);
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[22]);
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[23]);
                let b_taken = (p.r[19] as i32) >= 0;
                p.pc = if b_taken { 0x80154FD0 } else { 0x80154FA0 };
            }
            0x80154FA0 => {
                p.cycles += 12;
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[21] = p.r[16].wrapping_add(0x00000010);
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000058));
                p.r[4] = p.r[22] >> 28;
                p.r[4] = p.r[4] & 0x7;
                p.r[4] = p.r[4] << 2;
                p.r[21] = p.r[21].wrapping_add(p.r[4]);
                p.r[21] = p.r[21].wrapping_add(p.r[23]);
                p.r[22] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000054));
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[22]);
                p.w8(p.r[20].wrapping_add(0x00000004), p.r[23] as u8);
                p.pc = 0x80154FD0;
            }
            0x80154FD0 => {
                p.cycles += 11;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[4] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[20]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[20]);
                p.pc = 0x80155080;
            }
            0x80154FFC => {
                p.cycles += 33;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[21] = p.r[10] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[21]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[20]);
                p.r[4] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[10] = p.r[10].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[17] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[24].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[24].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[24]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[25].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[25].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[25]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[7]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.pc = 0x80155080;
            }
            0x80155080 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155088(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155088 => {
                p.cycles += 33;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x0000007C));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000084));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000088));
                p.r[5] = p.r[24].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[21]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[19]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[5] = p.r[25].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[22]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[23]);
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[23]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[20]);
                p.w32(p.r[13].wrapping_add(0x00000000), p.r[22]);
                p.w32(p.r[14].wrapping_add(0x00000000), p.r[21]);
                let j_tgt = p.r[31];
                p.w32(p.r[15].wrapping_add(0x00000000), p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015510C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFA3B8), 0u32);
                p.r[31] = 0x80155124;
                p.pc = 0x80145E80;
                return;
            }
            0x80155124 => {
                p.cycles += 7;
                p.r[4] = 0xF2000000;
                p.r[4] = p.r[4] | 0x2;
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0x80150000;
                p.r[7] = p.r[7].wrapping_add(0x000053A8);
                p.r[31] = 0x80155140;
                p.r[6] = 0u32 | 0x1000;
                p.pc = 0x80147D48;
                return;
            }
            0x80155140 => {
                p.cycles += 4;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005180), p.r[2]);
                p.r[31] = 0x80155150;
                p.pc = 0x80145E90;
                return;
            }
            0x80155150 => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00005180));
                p.r[31] = 0x80155160;
                p.pc = 0x80147D58;
                return;
            }
            0x80155160 => {
                p.cycles += 5;
                p.r[4] = 0xF2000000;
                p.r[4] = p.r[4] | 0x2;
                p.r[5] = 0u32 | 0xFFFF;
                p.r[31] = 0x80155174;
                p.r[6] = 0u32 | 0x1000;
                p.pc = 0x80155444;
                return;
            }
            0x80155174 => {
                p.cycles += 3;
                p.r[4] = 0xF2000000;
                p.r[31] = 0x80155180;
                p.r[4] = p.r[4] | 0x2;
                p.pc = 0x8015551C;
                return;
            }
            0x80155180 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEBFC), 0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005184), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801551A4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0xF2000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801551B8;
                p.r[4] = p.r[4] | 0x2;
                p.pc = 0x80155554;
                return;
            }
            0x801551B8 => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00005180));
                p.r[31] = 0x801551C8;
                p.pc = 0x80155434;
                return;
            }
            0x801551C8 => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00005180));
                p.r[31] = 0x801551D8;
                p.pc = 0x80155424;
                return;
            }
            0x801551D8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801551E8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0xF2000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801551FC;
                p.r[4] = p.r[4] | 0x2;
                p.pc = 0x801554E4;
                return;
            }
            0x801551FC => {
                p.cycles += 6;
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFA3B8));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80155214 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80155224;
                p.pc = 0x801551E8;
                return;
            }
            0x80155224 => {
                p.cycles += 21;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFEC04));
                p.r[3] = 0u32 | 0x89ED;
                p.r[4] = 0xED930000;
                p.r[4] = p.r[4] | 0xB971;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.op_multu(p.r[3], p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEC08), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEC04), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEC00), p.r[5]);
                p.r[6] = p.hi;
                p.r[2] = p.r[6] >> 16;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBF8), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80155280 } else { 0x80155278 };
            }
            0x80155278 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBF8), p.r[2] as u16);
                p.pc = 0x80155280;
            }
            0x80155280 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFEBF8)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x801552A0 } else { 0x80155298 };
            }
            0x80155298 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBF8), p.r[2] as u16);
                p.pc = 0x801552A0;
            }
            0x801552A0 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFEBF8)) as i16 as i32) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00005184));
                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801552C4 } else { 0x801552C0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801552c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801552C0 => {
                p.cycles += 1;
                p.on_break(0x801552C0);
                return;
            }
            0x801552C4 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBFA), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801552E4 } else { 0x801552DC };
            }
            0x801552DC => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBFA), p.r[2] as u16);
                p.pc = 0x801552E4;
            }
            0x801552E4 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEBFC));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEBFC), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015530C => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEBF8), p.r[4] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015531C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFEBF8)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015532C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFEBFA)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015533C => {
                p.cycles += 13;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFEC00));
                p.r[4] = 0x10620000;
                p.r[4] = p.r[4] | 0x4DD3;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_multu(p.r[2], p.r[4]);
                p.r[5] = p.hi;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5] >> 6;
                p.pc = j_tgt;
                return;
            }
            0x80155370 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEBFC));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155380 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80155390;
                p.pc = 0x801551E8;
                return;
            }
            0x80155390 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFEC04), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801553A8 => {
                p.cycles += 8;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFA3B8));
                p.r[3] = 0u32 | 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFA3B8), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801553C8 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x89ED;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = 0xED930000;
                p.r[2] = p.r[2] | 0xB971;
                p.op_multu(p.r[4], p.r[2]);
                p.r[5] = p.hi;
                p.r[3] = p.r[5] >> 16;
                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x80155418 } else { 0x801553EC };
            }
            0x801553EC => {
                p.cycles += 6;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00005184));
                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80155408 } else { 0x80155404 };
            }
            0x80155404 => {
                p.cycles += 1;
                p.on_break(0x80155404);
                return;
            }
            0x80155408 => {
                p.cycles += 4;
                p.r[3] = p.lo;
                                let b_taken = (p.r[3] as i32) > 0;
                p.pc = if b_taken { 0x8015541C } else { 0x80155418 };
            }
            0x80155418 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x8015541C;
            }
            0x8015541C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80155424 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000009);
                p.pc = j_tgt;
                return;
            }
            0x80155434 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000000D);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155444(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155444 => {
                p.cycles += 4;
                p.r[8] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0u32 | 0x48;
                p.pc = if b_taken { 0x8015545C } else { 0x80155454 };
            }
            0x80155454 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801554DC;
            }
            0x8015545C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEC10));
                p.r[3] = p.r[8] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[8] < 0x00000002 { 1 } else { 0 };
                p.w16(p.r[3].wrapping_add(0x00000004), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[5] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0x10;
                p.pc = if b_taken { 0x8015549C } else { 0x80155480 };
            }
            0x80155480 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0x1;
                p.pc = if b_taken { 0x8015548C } else { 0x80155488 };
            }
            0x80155488 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x49;
                p.pc = 0x8015548C;
            }
            0x8015548C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] & 0x1000;
                p.pc = if b_taken { 0x801554B8 } else { 0x80155494 };
            }
            0x80155494 => {
                p.cycles += 2;
                p.r[7] = p.r[7] | 0x100;
                p.pc = 0x801554B8;
            }
            0x8015549C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = p.r[6] & 0x1000;
                p.pc = if b_taken { 0x801554B8 } else { 0x801554A8 };
            }
            0x801554A8 => {
                p.cycles += 3;
                p.r[2] = p.r[6] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] & 0x1000;
                p.pc = if b_taken { 0x801554B8 } else { 0x801554B4 };
            }
            0x801554B4 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x248;
                p.pc = 0x801554B8;
            }
            0x801554B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[8] << 4;
                p.pc = if b_taken { 0x801554C4 } else { 0x801554C0 };
            }
            0x801554C0 => {
                p.cycles += 1;
                p.r[7] = p.r[7] | 0x10;
                p.pc = 0x801554C4;
            }
            0x801554C4 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFEC10));
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[7] as u16);
                p.pc = 0x801554DC;
            }
            0x801554DC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801554E4 => {
                p.cycles += 4;
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] << 4;
                p.pc = if b_taken { 0x80155510 } else { 0x801554F4 };
            }
            0x801554F4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEC10));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.pc = 0x80155514;
            }
            0x80155510 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155514;
            }
            0x80155514 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015551C => {
                p.cycles += 14;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[4] = p.r[2] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFEC0C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFEC14);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                p.r[3] = p.r[3] | p.r[4];
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155554 => {
                p.cycles += 14;
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[4] = p.r[4] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFEC0C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFEC14);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = !(0u32 | p.r[2]);
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = 0u32 | 0x1;
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

