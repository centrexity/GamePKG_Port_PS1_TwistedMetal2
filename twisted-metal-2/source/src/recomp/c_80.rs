// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80150C68 {
        if v_pc >= 0x8014FD60 && v_pc <= 0x8014FEEC { f_8014fd60(p); return; }
        if v_pc >= 0x8014FF24 && v_pc <= 0x801500D4 { f_8014ff24(p); return; }
        if v_pc >= 0x801500E0 && v_pc <= 0x80150324 { f_801500e0(p); return; }
        if v_pc >= 0x80150350 && v_pc <= 0x80150524 { f_80150350(p); return; }
        if v_pc >= 0x801505E4 && v_pc <= 0x801507A4 { f_801505e4(p); return; }
        if v_pc >= 0x801507A8 && v_pc <= 0x80150938 { f_801507a8(p); return; }
        if v_pc >= 0x80150950 && v_pc <= 0x80150AE4 { f_80150950(p); return; }
        if v_pc >= 0x80150AF4 && v_pc <= 0x80150C64 { f_80150af4(p); return; }
    } else {
        if v_pc >= 0x80150C68 && v_pc <= 0x80150DB4 { f_80150c68(p); return; }
        if v_pc >= 0x80150DBC && v_pc <= 0x80150F70 { f_80150dbc(p); return; }
        if v_pc >= 0x80150F98 && v_pc <= 0x80151168 { f_80150f98(p); return; }
        if v_pc >= 0x80151178 && v_pc <= 0x80151284 { f_80151178(p); return; }
        if v_pc >= 0x80151298 && v_pc <= 0x801513C4 { f_80151298(p); return; }
        if v_pc >= 0x801513C8 && v_pc <= 0x801515C8 { f_801513c8(p); return; }
        if v_pc >= 0x801515D8 && v_pc <= 0x80151700 { f_801515d8(p); return; }
        if v_pc >= 0x80151720 && v_pc <= 0x80151854 { f_80151720(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014fd60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014FD60 => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[7] as u16);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[9]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000728));
                                p.r[2] = if (p.r[3] as i32) < 200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8014FDB8 } else { 0x8014FDB4 };
            }
            0x8014FDB4 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000728), p.r[2]);
                p.pc = 0x8014FDB8;
            }
            0x8014FDB8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FDC0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000728));
                                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000728), p.r[5]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if p.r[5] < 0x00000029 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014FE00 } else { 0x8014FDD8 };
            }
            0x8014FDD8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 1;
                p.pc = if b_taken { 0x8014FDEC } else { 0x8014FDE0 };
            }
            0x8014FDE0 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000398));
                p.pc = 0x8014FDF0;
            }
            0x8014FDEC => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000724));
                p.pc = 0x8014FDF0;
            }
            0x8014FDF0 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x8014FE00;
            }
            0x8014FE00 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000728));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FE0C => {
                p.cycles += 5;
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r[7] << 16;
                let b_taken = p.r[7] != 0u32;
                p.pc = if b_taken { 0x8014FE40 } else { 0x8014FE20 };
            }
            0x8014FE20 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x8014FE48;
            }
            0x8014FE40 => {
                p.cycles += 2;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x8014FE48;
            }
            0x8014FE48 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FE50 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0xB504;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.pc = if b_taken { 0x8014FEDC } else { 0x8014FE60 };
            }
            0x8014FE60 => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) < 0;
                p.op_mult(p.r[5], p.r[5]);
                p.pc = if b_taken { 0x8014FED4 } else { 0x8014FEC4 };
            }
            0x8014FEC4 => {
                p.cycles += 4;
                p.r[9] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014FEE0 } else { 0x8014FED4 };
            }
            0x8014FED4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014FEE0;
            }
            0x8014FEDC => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8014FEE0;
            }
            0x8014FEE0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FEEC => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000039C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000011C));
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x00000728), 0u32);
                p.pc = 0x8014FF24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ff24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014FF24 => {
                p.cycles += 2;
                p.r[31] = 0x8014FF2C;
                p.pc = 0x8014FD3C;
                return;
            }
            0x8014FF2C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80150504 } else { 0x8014FF3C };
                if b_taken { return; }
            }
            0x8014FF3C => {
                p.cycles += 2;
                p.r[31] = 0x8014FF44;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x8014FDC0;
                return;
            }
            0x8014FF44 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80150504 } else { 0x8014FF4C };
                if b_taken { return; }
            }
            0x8014FF4C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8014FF2C } else { 0x8014FF74 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014FF74 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001070));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014FF8C => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8014FF2C } else { 0x8014FFB0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014FFB0 => {
                p.cycles += 10;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[7] = p.r[7] << 24;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.r[7] = p.r[7] ^ p.r[2];
                p.r[31] = 0x8014FFD8;
                p.r[7] = if p.r[7] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80150694;
                return;
            }
            0x8014FFD8 => {
                p.cycles += 5;
                p.w32(p.r[19].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x8014FFEC };
                if p.cycles >= p.next_event { return; }
            }
            0x8014FFEC => {
                p.cycles += 7;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80150008;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150A34;
                return;
            }
            0x80150008 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x80150018 };
                if p.cycles >= p.next_event { return; }
            }
            0x80150018 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80150028;
                p.pc = 0x80151F90;
                return;
            }
            0x80150028 => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                if p.cycles >= p.next_event { return; }
            }
            0x80150030 => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000015)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x80150054 };
                if p.cycles >= p.next_event { return; }
            }
            0x80150054 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80150064;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = 0x8014FE50;
                return;
            }
            0x80150064 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.pc = if b_taken { 0x8014FF2C } else { 0x8015006C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015006C => {
                p.cycles += 10;
                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80150094;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8014FE0C;
                return;
            }
            0x80150094 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[18] = p.r[2] & 0xFF;
                let b_taken = p.r[18] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014FF2C } else { 0x801500A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801500A8 => {
                p.cycles += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000014));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[31] = 0x801500D4;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x8014FD3C;
                return;
            }
            0x801500D4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x801500E0 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801500e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801500E0 => {
                p.cycles += 2;
                p.pc = 0x801500A8;
                return;
            }
            0x801500E8 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[31] = 0x801500FC;
                p.pc = 0x80150524;
                return;
            }
            0x801500FC => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                return;
            }
            0x80150104 => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x80150128 };
                if b_taken { return; }
            }
            0x80150128 => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[2]);
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8015018C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014FE0C;
                return;
            }
            0x8015018C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014FF2C } else { 0x8015019C };
                if b_taken { return; }
            }
            0x8015019C => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801501A0;
            }
            0x801501A0 => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000014));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[31] = 0x801501C4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x8014FD3C;
                return;
            }
            0x801501C4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801501A0 } else { 0x801501D8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801501D8 => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                return;
            }
            0x801501E0 => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000027)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x80150204 };
                if b_taken { return; }
            }
            0x80150204 => {
                p.cycles += 26;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[4] = p.r[18].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[31] = 0x8015026C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8015026C => {
                p.cycles += 11;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000024)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80150298;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8014FE0C;
                return;
            }
            0x80150298 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014FF2C } else { 0x801502A8 };
                if b_taken { return; }
            }
            0x801502A8 => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801502AC;
            }
            0x801502AC => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000014));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x801502D0;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x8014FD3C;
                return;
            }
            0x801502D0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801502AC } else { 0x801502E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801502E4 => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                return;
            }
            0x801502EC => {
                p.cycles += 14;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80150324;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014FE0C;
                return;
            }
            0x80150324 => {
                p.cycles += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x8014FF24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150350(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150350 => {
                p.cycles += 12;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[31] = 0x80150380;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014FE0C;
                return;
            }
            0x80150380 => {
                p.cycles += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x8014FF24;
                return;
            }
            0x801503AC => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014FF2C } else { 0x801503D0 };
                if b_taken { return; }
            }
            0x801503D0 => {
                p.cycles += 8;
                p.r[7] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[31] = 0x801503F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014FE0C;
                return;
            }
            0x801503F0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[31] = 0x80150404;
                p.pc = 0x80150804;
                return;
            }
            0x80150404 => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                return;
            }
            0x8015040C => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80150468 } else { 0x80150434 };
            }
            0x80150434 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80150444 } else { 0x80150440 };
            }
            0x80150440 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80150444;
            }
            0x80150444 => {
                p.cycles += 9;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.pc = 0x8015049C;
            }
            0x80150468 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x801504A0 } else { 0x80150470 };
            }
            0x80150470 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                p.pc = 0x8015049C;
            }
            0x8015049C => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.pc = 0x801504A0;
            }
            0x801504A0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014FF2C } else { 0x801504B0 };
                if b_taken { return; }
            }
            0x801504B0 => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801504B4;
            }
            0x801504B4 => {
                p.cycles += 13;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[6] = p.r16(p.r[5].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r16(p.r[5].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x801504E8;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8014FD3C;
                return;
            }
            0x801504E8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801504B4 } else { 0x801504FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801504FC => {
                p.cycles += 2;
                p.pc = 0x8014FF2C;
                return;
            }
            0x80150504 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150524 => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[7] = p.lo;
                p.r[4] = ((p.r[4] as i32) >> (p.r[2] & 31)) as u32;
                                p.op_mult(p.r[4], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[6] = p.lo;
                p.r[5] = ((p.r[5] as i32) >> (p.r[2] & 31)) as u32;
                                p.op_mult(p.r[5], p.r[5]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x1;
                p.r[2] = p.r[7].wrapping_add(p.r[6]);
                p.r[9] = p.lo;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[20] = p.r[2].wrapping_add(p.r[9]);
                p.pc = if b_taken { 0x80150670 } else { 0x801505E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801505e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801505E4 => {
                p.cycles += 1;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801505E8;
            }
            0x801505E8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80150670 } else { 0x801505F0 };
            }
            0x801505F0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015065C } else { 0x8015060C };
            }
            0x8015060C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015065C } else { 0x80150628 };
            }
            0x80150628 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = p.r[6] << 16;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[7] = p.r[7] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x80150658;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8014FD3C;
                return;
            }
            0x80150658 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015065C;
            }
            0x8015065C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801505E8 } else { 0x80150670 };
                if p.cycles >= p.next_event { return; }
            }
            0x80150670 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150694 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x801506C8;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80153FE4;
                return;
            }
            0x801506C8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801507A8 } else { 0x801506E0 };
                if b_taken { return; }
            }
            0x801506E0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801507A8 } else { 0x801506F8 };
                if b_taken { return; }
            }
            0x801506F8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801507A8 } else { 0x80150710 };
                if b_taken { return; }
            }
            0x80150710 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801507A4 } else { 0x80150724 };
            }
            0x80150724 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000030);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80150734;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80153FE4;
                return;
            }
            0x80150734 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801507A8 } else { 0x8015074C };
                if b_taken { return; }
            }
            0x8015074C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801507A4 } else { 0x80150760 };
            }
            0x80150760 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801507A8 } else { 0x80150778 };
                if b_taken { return; }
            }
            0x80150778 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801507A4 } else { 0x8015078C };
            }
            0x8015078C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801507A8 } else { 0x801507A4 };
                if b_taken { return; }
            }
            0x801507A4 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x801507A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801507a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801507A8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801507D4 } else { 0x801507B8 };
            }
            0x801507B8 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x801507D4 } else { 0x801507C0 };
            }
            0x801507C0 => {
                p.cycles += 5;
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.pc = 0x801507E4;
            }
            0x801507D4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x801507E4;
            }
            0x801507E4 => {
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
            0x80150804 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[22] = p.r[6].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32 | 0x1;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150844;
            }
            0x80150844 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015087C } else { 0x80150858 };
            }
            0x80150858 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80150864;
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.pc = 0x80150910;
                return;
            }
            0x80150864 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80150870 } else { 0x8015086C };
            }
            0x8015086C => {
                p.cycles += 1;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150870;
            }
            0x80150870 => {
                p.cycles += 3;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                let b_taken = p.r[20] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80150844 } else { 0x8015087C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015087C => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x801508B0 } else { 0x80150884 };
            }
            0x80150884 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801508E4 } else { 0x80150894 };
            }
            0x80150894 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = p.r[21] << 16;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x801508D8;
            }
            0x801508B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801508E4 } else { 0x801508C0 };
            }
            0x801508C0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = p.r[21] << 16;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x801508D8;
            }
            0x801508D8 => {
                p.cycles += 3;
                p.r[7] = p.r[22] << 16;
                p.r[31] = 0x801508E4;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8014FD3C;
                return;
            }
            0x801508E4 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150910 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.r[31] = 0x80150938;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.pc = 0x80153FE4;
                return;
            }
            0x80150938 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80150A14 } else { 0x80150950 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150950(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150950 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150A18 } else { 0x80150968 };
            }
            0x80150968 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150A18 } else { 0x80150980 };
            }
            0x80150980 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80150A10 } else { 0x80150994 };
            }
            0x80150994 => {
                p.cycles += 3;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801509A0;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80153FE4;
                return;
            }
            0x801509A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150A18 } else { 0x801509B8 };
            }
            0x801509B8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80150A10 } else { 0x801509CC };
            }
            0x801509CC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150A18 } else { 0x801509E4 };
            }
            0x801509E4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80150A14 } else { 0x801509F8 };
            }
            0x801509F8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = if (0u32 as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.pc = 0x80150A14;
            }
            0x80150A10 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x80150A14;
            }
            0x80150A14 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150A18;
            }
            0x80150A18 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150A34 => {
                p.cycles += 4;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80150A64 } else { 0x80150A44 };
            }
            0x80150A44 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x80150A6C;
            }
            0x80150A64 => {
                p.cycles += 2;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                p.pc = 0x80150A6C;
            }
            0x80150A6C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150A74 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x801A0000;
                p.r[17] = p.r[17].wrapping_add(0x00004ABC);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004AC4), p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004AC6), p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00004ACC), 0u32);
                p.w32(p.r[19].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x80150AC4;
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801495F8;
                return;
            }
            0x80150AC4 => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150B00 } else { 0x80150AD8 };
                if b_taken { return; }
            }
            0x80150AD8 => {
                p.cycles += 3;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80150AE4;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014FEEC;
                return;
            }
            0x80150AE4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80150B00 } else { 0x80150AF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150af4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150AF4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                p.w32(p.r[19].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80150B00;
            }
            0x80150B00 => {
                p.cycles += 10;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004ABC);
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
            0x80150B28 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000724), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150B34 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000039C), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150B40 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80150B54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80150E3C;
                return;
            }
            0x80150B54 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000072C), p.r[2]);
                p.r[31] = 0x80150B60;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150BD8;
                return;
            }
            0x80150B60 => {
                p.cycles += 4;
                p.r[16] = p.r[17] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x80150B70;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80120664;
                return;
            }
            0x80150B70 => {
                p.cycles += 2;
                p.r[31] = 0x80150B78;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150ED4;
                return;
            }
            0x80150B78 => {
                p.cycles += 2;
                p.r[31] = 0x80150B80;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150FC0;
                return;
            }
            0x80150B80 => {
                p.cycles += 7;
                p.r[2] = p.r[17].wrapping_add(0x00000001);
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80150B60 } else { 0x80150B9C };
                if p.cycles >= p.next_event { return; }
            }
            0x80150B9C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000072C));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150BB8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150BC8;
                p.pc = 0x8014A2EC;
                return;
            }
            0x80150BC8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150BD8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFEBCD);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x80150BFC;
            }
            0x80150BFC => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80150C10;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80150F70;
                return;
            }
            0x80150C10 => {
                p.cycles += 6;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[31] = 0x80150C28;
                p.r[17] = p.r[17].wrapping_add(0x00000002);
                p.pc = 0x80150F70;
                return;
            }
            0x80150C28 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 22 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80150BFC } else { 0x80150C34 };
                if p.cycles >= p.next_event { return; }
            }
            0x80150C34 => {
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
            0x80150C50 => {
                p.cycles += 5;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[4] & 0xFF;
                p.r[4] = if p.r[4] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80150C68 } else { 0x80150C64 };
                if b_taken { return; }
            }
            0x80150C64 => {
                p.cycles += 1;
                p.w8(p.r[28].wrapping_add(0x000003A0), p.r[2] as u8);
                p.pc = 0x80150C68;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150c68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150C68 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150C70 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000003A0)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150C7C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150C8C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CA4;
                return;
            }
            0x80150C8C => {
                p.cycles += 2;
                p.r[31] = 0x80150C94;
                p.pc = 0x8015109C;
                return;
            }
            0x80150C94 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150CA4 => {
                p.cycles += 5;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004AEC);
                p.pc = 0x80150CB8;
            }
            0x80150CB8 => {
                p.cycles += 6;
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80150CB8 } else { 0x80150CD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80150CD0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150CD8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80150CEC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8014A750;
                return;
            }
            0x80150CEC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80150CFC => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80150D34 } else { 0x80150D20 };
            }
            0x80150D20 => {
                p.cycles += 5;
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[7] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80150D8C } else { 0x80150D34 };
            }
            0x80150D34 => {
                p.cycles += 4;
                p.r[17] = p.r[4] & 0xFF;
                p.r[2] = 0u32 | 0x6;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80150D58 } else { 0x80150D44 };
            }
            0x80150D44 => {
                p.cycles += 3;
                p.r[4] = p.r[5] << 16;
                p.r[31] = 0x80150D50;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8014A750;
                return;
            }
            0x80150D50 => {
                p.cycles += 2;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80150DB4;
            }
            0x80150D58 => {
                p.cycles += 4;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x80150D68;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801510DC;
                return;
            }
            0x80150D68 => {
                p.cycles += 9;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004AEC);
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[6] as u8);
                p.r[2] = p.r[6] & 0xFF;
                p.pc = 0x80150DBC;
                return;
            }
            0x80150D8C => {
                p.cycles += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[6] & 0xFF;
                p.pc = if b_taken { 0x80150DBC } else { 0x80150D98 };
                if b_taken { return; }
            }
            0x80150D98 => {
                p.cycles += 7;
                p.r[2] = p.r[4] & 0xFF;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004AEC);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[6] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.pc = 0x80150DB4;
            }
            0x80150DB4 => {
                p.cycles += 2;
                                p.r[2] = p.r[6] & 0xFF;
                p.pc = 0x80150DBC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150dbc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150DBC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150DD4 => {
                p.cycles += 11;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004AEC);
                p.r[4] = p.r[4] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150E00 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150E10;
                p.pc = 0x80150C70;
                return;
            }
            0x80150E10 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80150E24 } else { 0x80150E1C };
            }
            0x80150E1C => {
                p.cycles += 2;
                p.r[31] = 0x80150E24;
                p.pc = 0x8015109C;
                return;
            }
            0x80150E24 => {
                p.cycles += 2;
                p.r[31] = 0x80150E2C;
                p.pc = 0x80151138;
                return;
            }
            0x80150E2C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150E3C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004BEC);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80150E58;
                p.r[6] = 0u32 | 0x100;
                p.pc = 0x80144968;
                return;
            }
            0x80150E58 => {
                p.cycles += 5;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004CEC);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80150E6C;
                p.r[6] = 0u32 | 0x100;
                p.pc = 0x80144968;
                return;
            }
            0x80150E6C => {
                p.cycles += 2;
                p.r[31] = 0x80150E74;
                p.pc = 0x8014A2A4;
                return;
            }
            0x80150E74 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0u32 | 0x1;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80150E84 => {
                p.cycles += 10;
                p.r[6] = p.r[6] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004BEC);
                p.r[6] = ((p.r[6] as i32) >> 9) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.w8(p.r[6].wrapping_add(0x00000000), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150EAC => {
                p.cycles += 10;
                p.r[5] = p.r[5] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004BEC);
                p.r[5] = ((p.r[5] as i32) >> 9) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150ED4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 9) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004BEC);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80150EFC;
                p.r[6] = 0u32 | 0x80;
                p.pc = 0x80144968;
                return;
            }
            0x80150EFC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150F0C => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 9) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004CEC);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80150F34;
                p.r[6] = 0u32 | 0x80;
                p.pc = 0x80144968;
                return;
            }
            0x80150F34 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150F44 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] & 0xFF;
                p.r[31] = 0x80150F5C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150EAC;
                return;
            }
            0x80150F5C => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 24;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80150F70 => {
                p.cycles += 10;
                p.r[6] = p.r[6] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004CEC);
                p.r[6] = ((p.r[6] as i32) >> 9) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.w8(p.r[6].wrapping_add(0x00000000), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150f98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80150F98 => {
                p.cycles += 10;
                p.r[5] = p.r[5] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004CEC);
                p.r[5] = ((p.r[5] as i32) >> 9) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80150FC0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80150FDC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150ED4;
                return;
            }
            0x80150FDC => {
                p.cycles += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004BEC);
                p.r[16] = p.r[16] << 7;
                p.r[6] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004CEC);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[16] | p.r[6];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[16].wrapping_add(0x00000080);
                p.pc = if b_taken { 0x8015105C } else { 0x80151008 };
            }
            0x80151008 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[16].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[16].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[16].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[16].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[16].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                let b_taken = p.r[16] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80151008 } else { 0x80151054 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151054 => {
                p.cycles += 2;
                p.pc = 0x80151088;
            }
            0x8015105C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                let b_taken = p.r[16] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8015105C } else { 0x80151088 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151088 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015109C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801510AC;
                p.pc = 0x8014A30C;
                return;
            }
            0x801510AC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801510BC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801510CC;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x8014A750;
                return;
            }
            0x801510CC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801510DC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004BEC);
                p.r[2] = p.r[5] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[31] = 0x80151110;
                p.pc = 0x8014A57C;
                return;
            }
            0x80151110 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80151120 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000003A4), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015112C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000003A8), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151138 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80151148;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80150C70;
                return;
            }
            0x80151148 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x80151178 } else { 0x80151158 };
                if b_taken { return; }
            }
            0x80151158 => {
                p.cycles += 2;
                p.r[31] = 0x80151160;
                p.pc = 0x8014A31C;
                return;
            }
            0x80151160 => {
                p.cycles += 2;
                p.r[31] = 0x80151168;
                p.pc = 0x8014A42C;
                return;
            }
            0x80151168 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000003AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B0), 0u32);
                p.pc = 0x801512E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151178(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151178 => {
                p.cycles += 2;
                p.r[31] = 0x80151180;
                p.pc = 0x8014A31C;
                return;
            }
            0x80151180 => {
                p.cycles += 2;
                p.r[31] = 0x80151188;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A784;
                return;
            }
            0x80151188 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151220 } else { 0x80151194 };
            }
            0x80151194 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003AC));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801511F4 } else { 0x801511A4 };
            }
            0x801511A4 => {
                p.cycles += 2;
                p.r[31] = 0x801511AC;
                p.pc = 0x801551E8;
                return;
            }
            0x801511AC => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003BC));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003B4));
                p.w32(p.r[28].wrapping_add(0x000003C0), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003C4), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80151230 } else { 0x801511CC };
            }
            0x801511CC => {
                p.cycles += 2;
                p.r[31] = 0x801511D4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A3CC;
                return;
            }
            0x801511D4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A8));
                                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[2]);
                p.r[31] = 0x801511E8;
                p.pc = 0x801551E8;
                return;
            }
            0x801511E8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000003BC), p.r[2]);
                p.pc = 0x80151230;
            }
            0x801511F4 => {
                p.cycles += 2;
                p.r[31] = 0x801511FC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A3CC;
                return;
            }
            0x801511FC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000003AC), p.r[16]);
                p.r[31] = 0x80151208;
                p.pc = 0x801551E8;
                return;
            }
            0x80151208 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003BC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003C4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[3]);
                p.pc = 0x80151230;
            }
            0x80151220 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003C4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[2]);
                p.pc = 0x80151230;
            }
            0x80151230 => {
                p.cycles += 2;
                p.r[31] = 0x80151238;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A784;
                return;
            }
            0x80151238 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801512D4 } else { 0x80151244 };
                if b_taken { return; }
            }
            0x80151244 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003B0));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801512A4 } else { 0x80151254 };
                if b_taken { return; }
            }
            0x80151254 => {
                p.cycles += 2;
                p.r[31] = 0x8015125C;
                p.pc = 0x801551E8;
                return;
            }
            0x8015125C => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003C8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003B8));
                p.w32(p.r[28].wrapping_add(0x000003CC), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003D0), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801512E4 } else { 0x8015127C };
                if b_taken { return; }
            }
            0x8015127C => {
                p.cycles += 2;
                p.r[31] = 0x80151284;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A3CC;
                return;
            }
            0x80151284 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A8));
                                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[2]);
                p.r[31] = 0x80151298;
                p.pc = 0x801551E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151298(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151298 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000003C8), p.r[2]);
                p.pc = 0x801512E4;
            }
            0x801512A4 => {
                p.cycles += 2;
                p.r[31] = 0x801512AC;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A3CC;
                return;
            }
            0x801512AC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000003B0), p.r[2]);
                p.r[31] = 0x801512BC;
                p.pc = 0x801551E8;
                return;
            }
            0x801512BC => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003C8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003D0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[3]);
                p.pc = 0x801512E4;
            }
            0x801512D4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003B0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003D0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[2]);
                p.pc = 0x801512E4;
            }
            0x801512E4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801512F8 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004E1C);
                p.pc = 0x80151304;
            }
            0x80151304 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151320 } else { 0x80151314 };
            }
            0x80151314 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80151330;
            }
            0x80151320 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80151304 } else { 0x80151330 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151330 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151338 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004E1C);
                p.pc = 0x80151344;
            }
            0x80151344 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80151360 } else { 0x80151354 };
            }
            0x80151354 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80151370;
            }
            0x80151360 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80151344 } else { 0x80151370 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151370 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151378 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[31] = 0x801513A0;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x801513A0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[28].wrapping_add(0x00000734), p.r[2]);
                p.r[31] = 0x801513B4;
                p.pc = 0x801521D0;
                return;
            }
            0x801513B4 => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                                let b_taken = p.r[6] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801513C8 } else { 0x801513C4 };
                if b_taken { return; }
            }
            0x801513C4 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                p.pc = 0x801513C8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801513c8(p: &mut Psx) {
    match p.pc {
            0x801513C8 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003EC));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[17] = 0x80200000;
                p.r[17] = p.r[17].wrapping_add(0xFFFF8AB8);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x801513EC;
                p.pc = 0x801491E8;
                return;
            }
            0x801513EC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x801513F8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x801513F8 => {
                p.cycles += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[4].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000730), p.r[2]);
                p.r[5] = p.r8(p.r[18].wrapping_add(0x00000027)) as u32;
                p.r[6] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000024)) as u32;
                p.r[16] = p.r[18].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.r[31] = 0x8015142C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014215C;
                return;
            }
            0x8015142C => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[5] = p.r8(p.r[18].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000024)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80151448;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.pc = 0x8014215C;
                return;
            }
            0x80151448 => {
                p.cycles += 15;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000730));
                p.r[5] = 0x801B0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC810);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFEB18);
                p.r[16] = 0x801F0000;
                p.r[16] = p.r[16].wrapping_add(0x00005A90);
                p.r[2] = 0u32 | 0x46;
                p.w32(p.r[3].wrapping_add(0x0000004C), p.r[16]);
                p.w32(p.r[3].wrapping_add(0x00000088), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x80151484;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x800CDC54;
                return;
            }
            0x80151484 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000038));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8015149C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80154690;
                return;
            }
            0x8015149C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801514B8 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003F0), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[3]);
                p.r[31] = 0x801514E4;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801521D0;
                return;
            }
            0x801514E4 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[17] = 0x80200000;
                p.r[17] = p.r[17].wrapping_add(0xFFFF8AB8);
                p.r[31] = 0x801514FC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801491E8;
                return;
            }
            0x801514FC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80151508;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x80151508 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x0000003C));
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFC810);
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFEB18);
                p.w32(p.r[28].wrapping_add(0x000003F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000730), p.r[5]);
                p.r[31] = 0x80151538;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014D3F4;
                return;
            }
            0x80151538 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151550 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000078C), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015155C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801F0000;
                p.r[16] = p.r[16].wrapping_add(0x00005A90);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80151578;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014E788;
                return;
            }
            0x80151578 => {
                p.cycles += 2;
                p.r[31] = 0x80151580;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150B28;
                return;
            }
            0x80151580 => {
                p.cycles += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFEB18);
                p.r[31] = 0x80151590;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014AAA0;
                return;
            }
            0x80151590 => {
                p.cycles += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0x00002CD0);
                p.r[31] = 0x801515A0;
                p.pc = 0x80153460;
                return;
            }
            0x801515A0 => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003F4), 0u32);
                p.r[31] = 0x801515B4;
                p.pc = 0x801515C8;
                return;
            }
            0x801515B4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801515C8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801515D8;
                p.pc = 0x801516D0;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801515d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801515D8 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004E1C);
                p.pc = 0x801515E4;
            }
            0x801515E4 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801515E4 } else { 0x801515F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801515F8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151608 => {
                p.cycles += 4;
                p.r[2] = 0x801F0000;
                p.r[2] = p.r[2].wrapping_add(0x00005A90);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151618 => {
                p.cycles += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEB18);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151628 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80151650 } else { 0x80151634 };
            }
            0x80151634 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80151634 } else { 0x80151650 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151650 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015165C => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000003D8), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015166C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000003E0), p.r[16]);
                p.r[31] = 0x80151688;
                p.pc = 0x8014E7BC;
                return;
            }
            0x80151688 => {
                p.cycles += 2;
                p.r[31] = 0x80151690;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150B34;
                return;
            }
            0x80151690 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801516A4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E0));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801516B0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801516B8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801516C0 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000003F4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801516D0 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004E6C);
                p.w32(p.r[28].wrapping_add(0x000003FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000400), 0u32);
                p.pc = 0x801516E4;
            }
            0x801516E4 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801516E4 } else { 0x801516F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801516F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151700 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000400));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x80151810 } else { 0x80151720 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151720(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151720 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80151810 } else { 0x80151730 };
            }
            0x80151730 => {
                p.cycles += 3;
                p.r[19] = 0u32 | 0x1;
                p.r[18] = 0x801A0000;
                p.r[18] = p.r[18].wrapping_add(0x00004E6C);
                p.pc = 0x8015173C;
            }
            0x8015173C => {
                p.cycles += 12;
                p.r[16] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E8));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801517FC } else { 0x8015176C };
            }
            0x8015176C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015178C } else { 0x8015177C };
            }
            0x8015177C => {
                p.cycles += 2;
                p.r[31] = 0x80151784;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801519DC;
                return;
            }
            0x80151784 => {
                p.cycles += 2;
                p.pc = 0x801517EC;
            }
            0x8015178C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x801517AC } else { 0x8015179C };
            }
            0x8015179C => {
                p.cycles += 2;
                p.r[31] = 0x801517A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151ACC;
                return;
            }
            0x801517A4 => {
                p.cycles += 2;
                p.pc = 0x801517EC;
            }
            0x801517AC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801517D0 } else { 0x801517C0 };
            }
            0x801517C0 => {
                p.cycles += 2;
                p.r[31] = 0x801517C8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151BC4;
                return;
            }
            0x801517C8 => {
                p.cycles += 2;
                p.pc = 0x801517EC;
            }
            0x801517D0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801517EC } else { 0x801517E4 };
            }
            0x801517E4 => {
                p.cycles += 2;
                p.r[31] = 0x801517EC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151CB8;
                return;
            }
            0x801517EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), p.r[19] as u8);
                p.pc = 0x801517FC;
            }
            0x801517FC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015173C } else { 0x80151810 };
                if p.cycles >= p.next_event { return; }
            }
            0x80151810 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151830 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801518BC } else { 0x80151840 };
                if b_taken { return; }
            }
            0x80151840 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003FC));
                                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015186C } else { 0x80151854 };
                if b_taken { return; }
            }
            0x80151854 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000010A8);
                p.r[31] = 0x80151864;
                p.pc = 0x801388A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

