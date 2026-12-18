// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80151188 {
        if v_pc >= 0x80150008 && v_pc <= 0x80150298 { f_80150008(p); return; }
        if v_pc >= 0x801502A8 && v_pc <= 0x801504FC { f_801502a8(p); return; }
        if v_pc >= 0x80150504 && v_pc <= 0x801507B8 { f_80150504(p); return; }
        if v_pc >= 0x801507C0 && v_pc <= 0x801509B8 { f_801507c0(p); return; }
        if v_pc >= 0x801509CC && v_pc <= 0x80150B80 { f_801509cc(p); return; }
        if v_pc >= 0x80150B9C && v_pc <= 0x80150D44 { f_80150b9c(p); return; }
        if v_pc >= 0x80150D50 && v_pc <= 0x80150F44 { f_80150d50(p); return; }
        if v_pc >= 0x80150F5C && v_pc <= 0x80151180 { f_80150f5c(p); return; }
    } else {
        if v_pc < 0x80151840 {
            if v_pc >= 0x80151188 && v_pc <= 0x801512E4 { f_80151188(p); return; }
            if v_pc >= 0x801512F8 && v_pc <= 0x801514FC { f_801512f8(p); return; }
            if v_pc >= 0x80151508 && v_pc <= 0x801516B0 { f_80151508(p); return; }
            if v_pc >= 0x801516B8 && v_pc <= 0x80151830 { f_801516b8(p); return; }
        } else {
            if v_pc >= 0x80151840 && v_pc <= 0x801519B0 { f_80151840(p); return; }
            if v_pc >= 0x801519B8 && v_pc <= 0x80151B88 { f_801519b8(p); return; }
            if v_pc >= 0x80151B9C && v_pc <= 0x80151D2C { f_80151b9c(p); return; }
            if v_pc >= 0x80151D30 && v_pc <= 0x80151E68 { f_80151d30(p); return; }
            if v_pc >= 0x80151E78 && v_pc <= 0x80151FFC { f_80151e78(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80150008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80150008 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x80150018;
            }
            0x80150018 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80150028;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80150028 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            0x80150030 => {
                cyc += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6]);
                                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000015)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x80150054;
            }
            0x80150054 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80150064;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8014FE50; return;
            }
            0x80150064 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x8015006C;
            }
            0x8015006C => {
                cyc += 10;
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
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x80150094 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[18] = p.r[2] & 0xFF;
                let b_taken = p.r[18] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x801500A8;
            }
            0x801500A8 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x801500D4 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x801500E0;
            }
            0x801500E0 => {
                cyc += 2;
                cur_pc = 0x801500A8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801500E8 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[4] = p.r32(p.r[5]);
                p.r[31] = 0x801500FC;
                p.cycles = cyc; p.pc = 0x80150524; return;
            }
            0x801500FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            0x80150104 => {
                cyc += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[6]);
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x80150128;
            }
            0x80150128 => {
                cyc += 25;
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
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x8015018C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x8015019C;
            }
            0x8015019C => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x801501A0;
            }
            0x801501A0 => {
                cyc += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000014));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[31] = 0x801501C4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x801501C4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801501A0 } else { 0x801501D8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801501D8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            0x801501E0 => {
                cyc += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[6]);
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000027)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x80150204;
            }
            0x80150204 => {
                cyc += 26;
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
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8015026C => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x80150298 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8014FF2C } else { 0x801502A8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801502a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801502A8 => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x801502AC;
            }
            0x801502AC => {
                cyc += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000014));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x801502D0;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x801502D0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801502AC } else { 0x801502E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801502E4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            0x801502EC => {
                cyc += 14;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6]);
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
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x80150324 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = 0x8014FF24; return;
            }
            0x80150350 => {
                cyc += 12;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[6]);
                                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[31] = 0x80150380;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x80150380 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = 0x8014FF24; return;
            }
            0x801503AC => {
                cyc += 9;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[3] = p.r32(p.r[6]);
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x801503D0;
            }
            0x801503D0 => {
                cyc += 8;
                p.r[7] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x0000001E);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[31] = 0x801503F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014FE0C; return;
            }
            0x801503F0 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[31] = 0x80150404;
                p.cycles = cyc; p.pc = 0x80150804; return;
            }
            0x80150404 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            0x8015040C => {
                cyc += 10;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[18] = p.r32(p.r[4]);
                                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80150468 } else { 0x80150434 };
            }
            0x80150434 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80150444 } else { 0x80150440 };
            }
            0x80150440 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80150444;
            }
            0x80150444 => {
                cyc += 9;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << (p.r[3] & 31);
                cur_pc = 0x8015049C;
            }
            0x80150468 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                cur_pc = if b_taken { 0x801504A0 } else { 0x80150470 };
            }
            0x80150470 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                p.r[2] = ((p.r[2] as i32) >> (p.r[3] & 31)) as u32;
                cur_pc = 0x8015049C;
            }
            0x8015049C => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                cur_pc = 0x801504A0;
            }
            0x801504A0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FF2C; return; }
                cur_pc = 0x801504B0;
            }
            0x801504B0 => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x801504B4;
            }
            0x801504B4 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x801504E8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801504B4 } else { 0x801504FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801504FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014FF2C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150504(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80150504 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150524 => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = p.r[5];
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
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[4] = 0x00000001;
                p.r[2] = p.r[7].wrapping_add(p.r[6]);
                p.r[9] = p.lo;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[20] = p.r[2].wrapping_add(p.r[9]);
                cur_pc = if b_taken { 0x80150670 } else { 0x801505E4 };
            }
            0x801505E4 => {
                cyc += 1;
                p.r[16] = p.r[19];
                cur_pc = 0x801505E8;
            }
            0x801505E8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80150670 } else { 0x801505F0 };
            }
            0x801505F0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015065C } else { 0x8015060C };
            }
            0x8015060C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015065C } else { 0x80150628 };
            }
            0x80150628 => {
                cyc += 12;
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
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x80150658 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8015065C;
            }
            0x8015065C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801505E8 } else { 0x80150670 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80150670 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150694 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[7];
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x801506C8;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x801506C8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801507A8 } else { 0x801506E0 };
            }
            0x801506E0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801507A8 } else { 0x801506F8 };
            }
            0x801506F8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801507A8 } else { 0x80150710 };
            }
            0x80150710 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801507A4 } else { 0x80150724 };
            }
            0x80150724 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000030);
                p.r[5] = p.r[18];
                p.r[31] = 0x80150734;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80150734 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801507A8 } else { 0x8015074C };
            }
            0x8015074C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801507A4 } else { 0x80150760 };
            }
            0x80150760 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801507A8 } else { 0x80150778 };
            }
            0x80150778 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801507A4 } else { 0x8015078C };
            }
            0x8015078C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801507A8 } else { 0x801507A4 };
            }
            0x801507A4 => {
                cyc += 1;
                p.w32(p.r[17], p.r[2]);
                cur_pc = 0x801507A8;
            }
            0x801507A8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801507D4; return; }
                cur_pc = 0x801507B8;
            }
            0x801507B8 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                p.r[2] = 0xFFFFFFFE;
                p.cycles = cyc; p.pc = if b_taken { 0x801507D4 } else { 0x801507C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801507c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801507C0 => {
                cyc += 5;
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[17], 0u32);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                cur_pc = 0x801507E4;
            }
            0x801507D4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17]);
                                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x801507E4;
            }
            0x801507E4 => {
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
            0x80150804 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[19] = p.r32(p.r[17]);
                p.r[22] = p.r[6];
                p.r[18] = 0x00000000;
                p.r[20] = 0x00000001;
                p.r[16] = p.r[19];
                cur_pc = 0x80150844;
            }
            0x80150844 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015087C } else { 0x80150858 };
            }
            0x80150858 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80150864;
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80150910; return;
            }
            0x80150864 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80150870 } else { 0x8015086C };
            }
            0x8015086C => {
                cyc += 1;
                p.r[20] = 0x00000000;
                cur_pc = 0x80150870;
            }
            0x80150870 => {
                cyc += 3;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                let b_taken = p.r[20] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80150844 } else { 0x8015087C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015087C => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                cur_pc = if b_taken { 0x801508B0 } else { 0x80150884 };
            }
            0x80150884 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801508E4 } else { 0x80150894 };
            }
            0x80150894 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = p.r[21] << 16;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                cur_pc = 0x801508D8;
            }
            0x801508B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801508E4 } else { 0x801508C0 };
            }
            0x801508C0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = p.r[21] << 16;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                cur_pc = 0x801508D8;
            }
            0x801508D8 => {
                cyc += 3;
                p.r[7] = p.r[22] << 16;
                p.r[31] = 0x801508E4;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x801508E4 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150910 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[18] = p.r[5];
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.r[31] = 0x80150938;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80150938 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80150A14; return; }
                cur_pc = 0x80150950;
            }
            0x80150950 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80150A18; return; }
                cur_pc = 0x80150968;
            }
            0x80150968 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80150A18; return; }
                cur_pc = 0x80150980;
            }
            0x80150980 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x80150A10; return; }
                cur_pc = 0x80150994;
            }
            0x80150994 => {
                cyc += 3;
                p.r[5] = p.r[18];
                p.r[31] = 0x801509A0;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x801509A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80150A18; return; }
                cur_pc = 0x801509B8;
            }
            0x801509B8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80150A10 } else { 0x801509CC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801509cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801509CC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x80150A18 } else { 0x801509E4 };
            }
            0x801509E4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0x00000001;
                cur_pc = if b_taken { 0x80150A14 } else { 0x801509F8 };
            }
            0x801509F8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = if (0u32 as i32) < (p.r[2] as i32) { 1 } else { 0 };
                cur_pc = 0x80150A14;
            }
            0x80150A10 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x80150A14;
            }
            0x80150A14 => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x80150A18;
            }
            0x80150A18 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150A34 => {
                cyc += 4;
                p.r[2] = p.r[5];
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x80150A64 } else { 0x80150A44 };
            }
            0x80150A44 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x80150A6C;
            }
            0x80150A64 => {
                cyc += 2;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                cur_pc = 0x80150A6C;
            }
            0x80150A6C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150A74 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x801A0000;
                p.r[17] = 0x801A4ABC;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32_ram(0x692AF, 0u32);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x692B1, 0, p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x692B1, 16, p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x692B3, 0u32);
                p.w32(p.r[19], 0u32);
                p.r[31] = 0x80150AC4;
                p.r[18] = p.r[6];
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x80150AC4 => {
                cyc += 5;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80150B00 } else { 0x80150AD8 };
            }
            0x80150AD8 => {
                cyc += 3;
                p.r[5] = p.r[18];
                p.r[31] = 0x80150AE4;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014FEEC; return;
            }
            0x80150AE4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80150B00 } else { 0x80150AF4 };
            }
            0x80150AF4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                p.w32(p.r[19], p.r[2]);
                cur_pc = 0x80150B00;
            }
            0x80150B00 => {
                cyc += 10;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4ABC;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150B28 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000724), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150B34 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000039C), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150B40 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80150B54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80150E3C; return;
            }
            0x80150B54 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000072C), p.r[2]);
                p.r[31] = 0x80150B60;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150BD8; return;
            }
            0x80150B60 => {
                cyc += 4;
                p.r[16] = p.r[17] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x80150B70;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80120664; return;
            }
            0x80150B70 => {
                cyc += 2;
                p.r[31] = 0x80150B78;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150ED4; return;
            }
            0x80150B78 => {
                cyc += 2;
                p.r[31] = 0x80150B80;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150FC0; return;
            }
            0x80150B80 => {
                cyc += 7;
                p.r[2] = p.r[17].wrapping_add(0x00000001);
                p.r[17] = p.r[2];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x80150B9C; return; }
                cur_pc = 0x80150B60;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150b9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80150B9C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000072C));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150BB8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150BC8;
                p.cycles = cyc; p.pc = 0x8014A2EC; return;
            }
            0x80150BC8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150BD8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017EBCD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x8017EBCC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x80150BFC;
            }
            0x80150BFC => {
                cyc += 5;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[5] = p.r8(p.r[16]) as u32;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80150C10;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80150F70; return;
            }
            0x80150C10 => {
                cyc += 6;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[5] = p.r8(p.r[16]) as u32;
                p.r[6] = 0x00000001;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[31] = 0x80150C28;
                p.r[17] = p.r[17].wrapping_add(0x00000002);
                p.cycles = cyc; p.pc = 0x80150F70; return;
            }
            0x80150C28 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 22 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80150BFC } else { 0x80150C34 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80150C34 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150C50 => {
                cyc += 5;
                p.r[2] = p.r[4];
                p.r[4] = p.r[4] & 0xFF;
                p.r[4] = if p.r[4] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80150C68 } else { 0x80150C64 };
            }
            0x80150C64 => {
                cyc += 1;
                p.w8(p.r[28].wrapping_add(0x000003A0), p.r[2] as u8);
                cur_pc = 0x80150C68;
            }
            0x80150C68 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150C70 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000003A0)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150C7C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150C8C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CA4; return;
            }
            0x80150C8C => {
                cyc += 2;
                p.r[31] = 0x80150C94;
                p.cycles = cyc; p.pc = 0x8015109C; return;
            }
            0x80150C94 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150CA4 => {
                cyc += 5;
                p.r[5] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4AEC;
                cur_pc = 0x80150CB8;
            }
            0x80150CB8 => {
                cyc += 6;
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2], 0u32 as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80150CB8 } else { 0x80150CD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80150CD0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150CD8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80150CEC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A750; return;
            }
            0x80150CEC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150CFC => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[6] = 0x00000000;
                p.r[3] = p.r[5];
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80150D34 } else { 0x80150D20 };
            }
            0x80150D20 => {
                cyc += 5;
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x00000002;
                let b_taken = p.r[7] != p.r[2];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80150D8C; return; }
                cur_pc = 0x80150D34;
            }
            0x80150D34 => {
                cyc += 4;
                p.r[17] = p.r[4] & 0xFF;
                p.r[2] = 0x00000006;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80150D58; return; }
                cur_pc = 0x80150D44;
            }
            0x80150D44 => {
                cyc += 3;
                p.r[4] = p.r[5] << 16;
                p.r[31] = 0x80150D50;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A750; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150d50(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80150D50 => {
                cyc += 2;
                p.r[6] = p.r[2];
                cur_pc = 0x80150DB4;
            }
            0x80150D58 => {
                cyc += 4;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x80150D68;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801510DC; return;
            }
            0x80150D68 => {
                cyc += 9;
                p.r[6] = p.r[2];
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4AEC;
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2], p.r[6] as u8);
                p.r[2] = p.r[6] & 0xFF;
                cur_pc = 0x80150DBC;
            }
            0x80150D8C => {
                cyc += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[6] & 0xFF;
                cur_pc = if b_taken { 0x80150DBC } else { 0x80150D98 };
            }
            0x80150D98 => {
                cyc += 7;
                p.r[2] = p.r[4] & 0xFF;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4AEC;
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[6] = p.r8(p.r[2]) as u32;
                cur_pc = 0x80150DB4;
            }
            0x80150DB4 => {
                cyc += 2;
                                p.r[2] = p.r[6] & 0xFF;
                cur_pc = 0x80150DBC;
            }
            0x80150DBC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150DD4 => {
                cyc += 11;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4AEC;
                p.r[4] = p.r[4] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w8(p.r[4], p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150E00 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80150E10;
                p.cycles = cyc; p.pc = 0x80150C70; return;
            }
            0x80150E10 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80150E24 } else { 0x80150E1C };
            }
            0x80150E1C => {
                cyc += 2;
                p.r[31] = 0x80150E24;
                p.cycles = cyc; p.pc = 0x8015109C; return;
            }
            0x80150E24 => {
                cyc += 2;
                p.r[31] = 0x80150E2C;
                p.cycles = cyc; p.pc = 0x80151138; return;
            }
            0x80150E2C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150E3C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4BEC;
                p.r[5] = 0x00000000;
                p.r[31] = 0x80150E58;
                p.r[6] = 0x00000100;
                p.cycles = cyc; p.pc = 0x80144968; return;
            }
            0x80150E58 => {
                cyc += 5;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4CEC;
                p.r[5] = 0x00000000;
                p.r[31] = 0x80150E6C;
                p.r[6] = 0x00000100;
                p.cycles = cyc; p.pc = 0x80144968; return;
            }
            0x80150E6C => {
                cyc += 2;
                p.r[31] = 0x80150E74;
                p.cycles = cyc; p.pc = 0x8014A2A4; return;
            }
            0x80150E74 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0x00000001;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150E84 => {
                cyc += 10;
                p.r[6] = p.r[6] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4BEC;
                p.r[6] = ((p.r[6] as i32) >> 9) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.w8(p.r[6], p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150EAC => {
                cyc += 10;
                p.r[5] = p.r[5] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4BEC;
                p.r[5] = ((p.r[5] as i32) >> 9) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[5]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150ED4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 9) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4BEC;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = 0x00000000;
                p.r[31] = 0x80150EFC;
                p.r[6] = 0x00000080;
                p.cycles = cyc; p.pc = 0x80144968; return;
            }
            0x80150EFC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150F0C => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 9) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4CEC;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = 0x00000000;
                p.r[31] = 0x80150F34;
                p.r[6] = 0x00000080;
                p.cycles = cyc; p.pc = 0x80144968; return;
            }
            0x80150F34 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150F44 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] & 0xFF;
                p.r[31] = 0x80150F5C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150EAC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80150f5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80150F5C => {
                cyc += 5;
                p.r[2] = p.r[2] << 24;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150F70 => {
                cyc += 10;
                p.r[6] = p.r[6] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4CEC;
                p.r[6] = ((p.r[6] as i32) >> 9) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.w8(p.r[6], p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150F98 => {
                cyc += 10;
                p.r[5] = p.r[5] << 16;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4CEC;
                p.r[5] = ((p.r[5] as i32) >> 9) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[5]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80150FC0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80150FDC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150ED4; return;
            }
            0x80150FDC => {
                cyc += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4BEC;
                p.r[16] = p.r[16] << 7;
                p.r[6] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4CEC;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[16] | p.r[6];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[16].wrapping_add(0x00000080);
                cur_pc = if b_taken { 0x8015105C } else { 0x80151008 };
            }
            0x80151008 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[16].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[16], p.r[2]);
                p.r[3] = p.op_lwl(p.r[16].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[16].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[16].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[16].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[6], p.r[2]);
                p.op_swl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                let b_taken = p.r[16] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80151008 } else { 0x80151054 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151054 => {
                cyc += 2;
                cur_pc = 0x80151088;
            }
            0x8015105C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.w32(p.r[6], p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                let b_taken = p.r[16] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8015105C } else { 0x80151088 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151088 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015109C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801510AC;
                p.cycles = cyc; p.pc = 0x8014A30C; return;
            }
            0x801510AC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801510BC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801510CC;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8014A750; return;
            }
            0x801510CC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801510DC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4BEC;
                p.r[2] = p.r[5] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r8(p.r[2]) as u32;
                p.r[31] = 0x80151110;
                p.cycles = cyc; p.pc = 0x8014A57C; return;
            }
            0x80151110 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151120 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000003A4), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015112C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000003A8), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151138 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80151148;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80150C70; return;
            }
            0x80151148 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = 0x00000001;
                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x80151178 } else { 0x80151158 };
            }
            0x80151158 => {
                cyc += 2;
                p.r[31] = 0x80151160;
                p.cycles = cyc; p.pc = 0x8014A31C; return;
            }
            0x80151160 => {
                cyc += 2;
                p.r[31] = 0x80151168;
                p.cycles = cyc; p.pc = 0x8014A42C; return;
            }
            0x80151168 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000003AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B0), 0u32);
                p.cycles = cyc; p.pc = 0x801512E4; return;
            }
            0x80151178 => {
                cyc += 2;
                p.r[31] = 0x80151180;
                p.cycles = cyc; p.pc = 0x8014A31C; return;
            }
            0x80151180 => {
                cyc += 2;
                p.r[31] = 0x80151188;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A784; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151188(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151188 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151220 } else { 0x80151194 };
            }
            0x80151194 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003AC));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801511F4 } else { 0x801511A4 };
            }
            0x801511A4 => {
                cyc += 2;
                p.r[31] = 0x801511AC;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x801511AC => {
                cyc += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003BC));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003B4));
                p.w32(p.r[28].wrapping_add(0x000003C0), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003C4), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80151230 } else { 0x801511CC };
            }
            0x801511CC => {
                cyc += 2;
                p.r[31] = 0x801511D4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A3CC; return;
            }
            0x801511D4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A8));
                                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[2]);
                p.r[31] = 0x801511E8;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x801511E8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000003BC), p.r[2]);
                cur_pc = 0x80151230;
            }
            0x801511F4 => {
                cyc += 2;
                p.r[31] = 0x801511FC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A3CC; return;
            }
            0x801511FC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000003AC), p.r[16]);
                p.r[31] = 0x80151208;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80151208 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003BC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003C4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[3]);
                cur_pc = 0x80151230;
            }
            0x80151220 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003C4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B4), p.r[2]);
                cur_pc = 0x80151230;
            }
            0x80151230 => {
                cyc += 2;
                p.r[31] = 0x80151238;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A784; return;
            }
            0x80151238 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801512D4 } else { 0x80151244 };
            }
            0x80151244 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003B0));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801512A4 } else { 0x80151254 };
            }
            0x80151254 => {
                cyc += 2;
                p.r[31] = 0x8015125C;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x8015125C => {
                cyc += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003C8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003B8));
                p.w32(p.r[28].wrapping_add(0x000003CC), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003D0), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801512E4 } else { 0x8015127C };
            }
            0x8015127C => {
                cyc += 2;
                p.r[31] = 0x80151284;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A3CC; return;
            }
            0x80151284 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A8));
                                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[2]);
                p.r[31] = 0x80151298;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80151298 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000003C8), p.r[2]);
                cur_pc = 0x801512E4;
            }
            0x801512A4 => {
                cyc += 2;
                p.r[31] = 0x801512AC;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A3CC; return;
            }
            0x801512AC => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000003B0), p.r[2]);
                p.r[31] = 0x801512BC;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x801512BC => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003C8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003D0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[3]);
                cur_pc = 0x801512E4;
            }
            0x801512D4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003A4));
                p.w32(p.r[28].wrapping_add(0x000003B0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003D0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003B8), p.r[2]);
                cur_pc = 0x801512E4;
            }
            0x801512E4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801512f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801512F8 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4E1C;
                cur_pc = 0x80151304;
            }
            0x80151304 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80151320 } else { 0x80151314 };
            }
            0x80151314 => {
                cyc += 3;
                p.w32(p.r[3], p.r[4]);
                cur_pc = 0x80151330;
            }
            0x80151320 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80151304 } else { 0x80151330 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151330 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151338 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4E1C;
                cur_pc = 0x80151344;
            }
            0x80151344 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80151360 } else { 0x80151354 };
            }
            0x80151354 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                cur_pc = 0x80151370;
            }
            0x80151360 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80151344 } else { 0x80151370 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151370 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151378 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[31] = 0x801513A0;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x801513A0 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[28].wrapping_add(0x00000734), p.r[2]);
                p.r[31] = 0x801513B4;
                p.cycles = cyc; p.pc = 0x801521D0; return;
            }
            0x801513B4 => {
                cyc += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                                let b_taken = p.r[6] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801513C8 } else { 0x801513C4 };
            }
            0x801513C4 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                cur_pc = 0x801513C8;
            }
            0x801513C8 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003EC));
                p.r[4] = p.r[16];
                p.r[17] = 0x80200000;
                p.r[17] = 0x801F8AB8;
                p.r[5] = 0x801F8AB8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x801513EC;
                p.cycles = cyc; p.pc = 0x801491E8; return;
            }
            0x801513EC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x801513F8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            0x801513F8 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x8015142C => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[5] = p.r8(p.r[18].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000024)) as u32;
                p.r[6] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80151448;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x80151448 => {
                cyc += 15;
                p.r[4] = p.r[18];
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000730));
                p.r[5] = 0x801B0000;
                p.r[5] = 0x801AC810;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801AEB18;
                p.r[16] = 0x801F0000;
                p.r[16] = 0x801F5A90;
                p.r[2] = 0x00000046;
                p.w32(p.r[3].wrapping_add(0x0000004C), p.r[16]);
                p.w32(p.r[3].wrapping_add(0x00000088), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x80151484;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.cycles = cyc; p.pc = 0x800CDC54; return;
            }
            0x80151484 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000038));
                p.r[4] = p.r[18];
                p.r[31] = 0x8015149C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80154690; return;
            }
            0x8015149C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801514B8 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003F0), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[3]);
                p.r[31] = 0x801514E4;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801521D0; return;
            }
            0x801514E4 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.r[4] = p.r[16];
                p.r[17] = 0x80200000;
                p.r[17] = 0x801F8AB8;
                p.r[31] = 0x801514FC;
                p.r[5] = 0x801F8AB8;
                p.cycles = cyc; p.pc = 0x801491E8; return;
            }
            0x801514FC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80151508;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151508(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151508 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x0000003C));
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AC810;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801AEB18;
                p.w32(p.r[28].wrapping_add(0x000003F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000730), p.r[5]);
                p.r[31] = 0x80151538;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014D3F4; return;
            }
            0x80151538 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151550 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000078C), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015155C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801F0000;
                p.r[16] = 0x801F5A90;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80151578;
                p.r[4] = 0x801F5A90;
                p.cycles = cyc; p.pc = 0x8014E788; return;
            }
            0x80151578 => {
                cyc += 2;
                p.r[31] = 0x80151580;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150B28; return;
            }
            0x80151580 => {
                cyc += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AEB18;
                p.r[31] = 0x80151590;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8014AAA0; return;
            }
            0x80151590 => {
                cyc += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801B2CD0;
                p.r[31] = 0x801515A0;
                p.cycles = cyc; p.pc = 0x80153460; return;
            }
            0x801515A0 => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000003F4), 0u32);
                p.r[31] = 0x801515B4;
                p.cycles = cyc; p.pc = 0x801515C8; return;
            }
            0x801515B4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801515C8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801515D8;
                p.cycles = cyc; p.pc = 0x801516D0; return;
            }
            0x801515D8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4E1C;
                cur_pc = 0x801515E4;
            }
            0x801515E4 => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801515E4 } else { 0x801515F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801515F8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151608 => {
                cyc += 4;
                p.r[2] = 0x801F0000;
                p.r[2] = 0x801F5A90;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151618 => {
                cyc += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AEB18;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151628 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80151650 } else { 0x80151634 };
            }
            0x80151634 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80151634 } else { 0x80151650 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151650 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015165C => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000003D8), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015166C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000003E0), p.r[16]);
                p.r[31] = 0x80151688;
                p.cycles = cyc; p.pc = 0x8014E7BC; return;
            }
            0x80151688 => {
                cyc += 2;
                p.r[31] = 0x80151690;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150B34; return;
            }
            0x80151690 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801516A4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E0));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801516B0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801516b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801516B8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801516C0 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000003F4), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801516D0 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4E6C;
                p.w32(p.r[28].wrapping_add(0x000003FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000400), 0u32);
                cur_pc = 0x801516E4;
            }
            0x801516E4 => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801516E4 } else { 0x801516F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801516F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151700 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000400));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x80151810 } else { 0x80151720 };
            }
            0x80151720 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x80151810 } else { 0x80151730 };
            }
            0x80151730 => {
                cyc += 3;
                p.r[19] = 0x00000001;
                p.r[18] = 0x801A0000;
                p.r[18] = 0x801A4E6C;
                cur_pc = 0x8015173C;
            }
            0x8015173C => {
                cyc += 12;
                p.r[16] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E8));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801517FC } else { 0x8015176C };
            }
            0x8015176C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015178C } else { 0x8015177C };
            }
            0x8015177C => {
                cyc += 2;
                p.r[31] = 0x80151784;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801519DC; return;
            }
            0x80151784 => {
                cyc += 2;
                cur_pc = 0x801517EC;
            }
            0x8015178C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x801517AC } else { 0x8015179C };
            }
            0x8015179C => {
                cyc += 2;
                p.r[31] = 0x801517A4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151ACC; return;
            }
            0x801517A4 => {
                cyc += 2;
                cur_pc = 0x801517EC;
            }
            0x801517AC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801517D0 } else { 0x801517C0 };
            }
            0x801517C0 => {
                cyc += 2;
                p.r[31] = 0x801517C8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151BC4; return;
            }
            0x801517C8 => {
                cyc += 2;
                cur_pc = 0x801517EC;
            }
            0x801517D0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801517EC } else { 0x801517E4 };
            }
            0x801517E4 => {
                cyc += 2;
                p.r[31] = 0x801517EC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151CB8; return;
            }
            0x801517EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), p.r[19] as u8);
                cur_pc = 0x801517FC;
            }
            0x801517FC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8015173C } else { 0x80151810 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151810 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151830 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = p.r[4];
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.cycles = cyc; p.pc = if b_taken { 0x801518BC } else { 0x80151840 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151840(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151840 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003FC));
                                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015186C } else { 0x80151854 };
            }
            0x80151854 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D10A8;
                p.r[31] = 0x80151864;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80151864 => {
                cyc += 2;
                cur_pc = 0x801518BC;
            }
            0x8015186C => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8015189C } else { 0x80151874 };
            }
            0x80151874 => {
                cyc += 3;
                p.r[6] = p.r[4];
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4E6C;
                cur_pc = 0x80151880;
            }
            0x80151880 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == p.r[5];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x801518BC } else { 0x80151890 };
            }
            0x80151890 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80151880 } else { 0x8015189C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015189C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4E6C;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000003FC), p.r[2]);
                cur_pc = 0x801518BC;
            }
            0x801518BC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801518CC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000400), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801518D8 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000400), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801518E8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801519C8; return; }
                cur_pc = 0x80151908;
            }
            0x80151908 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E8));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801519C8; return; }
                cur_pc = 0x80151934;
            }
            0x80151934 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80151954 } else { 0x80151944 };
            }
            0x80151944 => {
                cyc += 2;
                p.r[31] = 0x8015194C;
                p.cycles = cyc; p.pc = 0x801519DC; return;
            }
            0x8015194C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801519B8; return;
            }
            0x80151954 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80151978 } else { 0x80151968 };
            }
            0x80151968 => {
                cyc += 2;
                p.r[31] = 0x80151970;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151ACC; return;
            }
            0x80151970 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801519B8; return;
            }
            0x80151978 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8015199C } else { 0x8015198C };
            }
            0x8015198C => {
                cyc += 2;
                p.r[31] = 0x80151994;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151BC4; return;
            }
            0x80151994 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801519B8; return;
            }
            0x8015199C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x801519B8; return; }
                cur_pc = 0x801519B0;
            }
            0x801519B0 => {
                cyc += 2;
                p.r[31] = 0x801519B8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151CB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801519b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801519B8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                p.r[3] = 0x00000001;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), p.r[3] as u8);
                cur_pc = 0x801519C8;
            }
            0x801519C8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801519DC => {
                cyc += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151AB8 } else { 0x80151A18 };
            }
            0x80151A18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80151A30 } else { 0x80151A28 };
            }
            0x80151A28 => {
                cyc += 2;
                p.r[31] = 0x80151A30;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80151DF4; return;
            }
            0x80151A30 => {
                cyc += 11;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151A68 } else { 0x80151A5C };
            }
            0x80151A5C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                cur_pc = 0x80151A68;
            }
            0x80151A68 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151A9C } else { 0x80151A78 };
            }
            0x80151A78 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80151A9C } else { 0x80151A8C };
            }
            0x80151A8C => {
                cyc += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151A9C;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80151A9C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80151AB4 } else { 0x80151AAC };
            }
            0x80151AAC => {
                cyc += 2;
                p.r[31] = 0x80151AB4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80151DF4; return;
            }
            0x80151AB4 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                cur_pc = 0x80151AB8;
            }
            0x80151AB8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151ACC => {
                cyc += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80151BB0; return; }
                cur_pc = 0x80151B08;
            }
            0x80151B08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80151B20 } else { 0x80151B18 };
            }
            0x80151B18 => {
                cyc += 2;
                p.r[31] = 0x80151B20;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80151DF4; return;
            }
            0x80151B20 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80151B4C } else { 0x80151B44 };
            }
            0x80151B44 => {
                cyc += 2;
                p.r[31] = 0x80151B4C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80151DF4; return;
            }
            0x80151B4C => {
                cyc += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x80151B74 } else { 0x80151B60 };
            }
            0x80151B60 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80151B78 } else { 0x80151B74 };
            }
            0x80151B74 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                cur_pc = 0x80151B78;
            }
            0x80151B78 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80151BAC; return; }
                cur_pc = 0x80151B88;
            }
            0x80151B88 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x80151BAC } else { 0x80151B9C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151b9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151B9C => {
                cyc += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151BAC;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80151BAC => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                cur_pc = 0x80151BB0;
            }
            0x80151BB0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151BC4 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151CA4 } else { 0x80151C00 };
            }
            0x80151C00 => {
                cyc += 2;
                p.r[31] = 0x80151C08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80151C08 => {
                cyc += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80151C24 } else { 0x80151C20 };
            }
            0x80151C20 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151C20); return;
            }
            0x80151C24 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80151C3C } else { 0x80151C30 };
            }
            0x80151C30 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80151C3C } else { 0x80151C38 };
            }
            0x80151C38 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151C38); return;
            }
            0x80151C3C => {
                cyc += 7;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80151C60 } else { 0x80151C58 };
            }
            0x80151C58 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                cur_pc = 0x80151C64;
            }
            0x80151C60 => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x80151C64;
            }
            0x80151C64 => {
                cyc += 2;
                p.r[31] = 0x80151C6C;
                p.cycles = cyc; p.pc = 0x80151DF4; return;
            }
            0x80151C6C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151CA0 } else { 0x80151C7C };
            }
            0x80151C7C => {
                cyc += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80151CA0 } else { 0x80151C90 };
            }
            0x80151C90 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151CA0;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80151CA0 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                cur_pc = 0x80151CA4;
            }
            0x80151CA4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151CB8 => {
                cyc += 18;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80151DD4; return; }
                cur_pc = 0x80151D00;
            }
            0x80151D00 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[17] = 0x00000000;
                p.r[3] = 0x00000001;
                p.r[19] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[16] = p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x80151D30; return; }
                cur_pc = 0x80151D18;
            }
            0x80151D18 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                cur_pc = 0x80151D1C;
            }
            0x80151D1C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x80151D1C } else { 0x80151D2C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151D2C => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80151D30; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151d30(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151D30 => {
                cyc += 2;
                p.r[31] = 0x80151D38;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80151D38 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x80151D4C } else { 0x80151D48 };
            }
            0x80151D48 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151D48); return;
            }
            0x80151D4C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80151D64 } else { 0x80151D58 };
            }
            0x80151D58 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80151D64 } else { 0x80151D60 };
            }
            0x80151D60 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151D60); return;
            }
            0x80151D64 => {
                cyc += 3;
                p.r[5] = p.hi;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80151D9C } else { 0x80151D70 };
            }
            0x80151D70 => {
                cyc += 1;
                p.r[2] = p.r[16].wrapping_sub(p.r[3]);
                cur_pc = 0x80151D74;
            }
            0x80151D74 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151D8C } else { 0x80151D84 };
            }
            0x80151D84 => {
                cyc += 2;
                p.r[19] = p.r[3].wrapping_add(0x00000001);
                cur_pc = 0x80151D9C;
            }
            0x80151D8C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x80151D74 } else { 0x80151D9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80151D9C => {
                cyc += 5;
                p.w8(p.r[18].wrapping_add(0x0000000C), p.r[19] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151DD4 } else { 0x80151DB0 };
            }
            0x80151DB0 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80151DD4 } else { 0x80151DC4 };
            }
            0x80151DC4 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000001C));
                p.r[31] = 0x80151DD4;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80151DD4 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151DF4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                let b_taken = p.r[5] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x80151E84; return; }
                cur_pc = 0x80151E08;
            }
            0x80151E08 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80151E78; return; }
                cur_pc = 0x80151E24;
            }
            0x80151E24 => {
                cyc += 2;
                p.r[31] = 0x80151E2C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80151E2C => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80151E50 } else { 0x80151E4C };
            }
            0x80151E4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151E4C); return;
            }
            0x80151E50 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80151E68 } else { 0x80151E5C };
            }
            0x80151E5C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80151E68 } else { 0x80151E64 };
            }
            0x80151E64 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151E64); return;
            }
            0x80151E68 => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x80151EF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151e78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80151E78 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                cur_pc = 0x80151EF8;
            }
            0x80151E84 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80151EF4 } else { 0x80151EA0 };
            }
            0x80151EA0 => {
                cyc += 2;
                p.r[31] = 0x80151EA8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80151EA8 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80151ECC } else { 0x80151EC8 };
            }
            0x80151EC8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151EC8); return;
            }
            0x80151ECC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80151EE4 } else { 0x80151ED8 };
            }
            0x80151ED8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80151EE4 } else { 0x80151EE0 };
            }
            0x80151EE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80151EE0); return;
            }
            0x80151EE4 => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80151EF8;
            }
            0x80151EF4 => {
                cyc += 1;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                cur_pc = 0x80151EF8;
            }
            0x80151EF8 => {
                cyc += 7;
                                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151F14 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80151F80 } else { 0x80151F20 };
            }
            0x80151F20 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[5] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151F80 } else { 0x80151F34 };
            }
            0x80151F34 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80151F80 } else { 0x80151F48 };
            }
            0x80151F48 => {
                cyc += 5;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[5] as u8);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80151F80 } else { 0x80151F5C };
            }
            0x80151F5C => {
                cyc += 5;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80151F80 } else { 0x80151F70 };
            }
            0x80151F70 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80151F80;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x80151F80 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80151F90 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[16] = p.r[5];
                p.r[5] = p.r[2] & 0xFF;
                p.r[2] = 0x00000003;
                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801520D0; return; }
                cur_pc = 0x80151FB8;
            }
            0x80151FB8 => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[17] = p.r[4];
                cur_pc = if b_taken { 0x80151FD0 } else { 0x80151FC0 };
            }
            0x80151FC0 => {
                cyc += 4;
                p.w16(p.r[4].wrapping_add(0x0000000E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x0000000C), 0u32 as u8);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80152094; return;
            }
            0x80151FD0 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x80152074; return; }
                cur_pc = 0x80151FDC;
            }
            0x80151FDC => {
                cyc += 8;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015200C; return; }
                cur_pc = 0x80151FFC;
            }
            0x80151FFC => {
                cyc += 2;
                p.r[31] = 0x80152004;
                p.cycles = cyc; p.pc = 0x801519DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

