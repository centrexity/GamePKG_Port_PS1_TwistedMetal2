// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F3038 {
        if v_pc >= 0x800F2024 && v_pc <= 0x800F21E0 { f_800f2024(p); return; }
        if v_pc >= 0x800F21F0 && v_pc <= 0x800F2454 { f_800f21f0(p); return; }
        if v_pc >= 0x800F245C && v_pc <= 0x800F2650 { f_800f245c(p); return; }
        if v_pc >= 0x800F2668 && v_pc <= 0x800F290C { f_800f2668(p); return; }
        if v_pc >= 0x800F2910 && v_pc <= 0x800F2A4C { f_800f2910(p); return; }
        if v_pc >= 0x800F2A60 && v_pc <= 0x800F2BA0 { f_800f2a60(p); return; }
        if v_pc >= 0x800F2BE0 && v_pc <= 0x800F2E2C { f_800f2be0(p); return; }
        if v_pc >= 0x800F2E40 && v_pc <= 0x800F3030 { f_800f2e40(p); return; }
    } else {
        if v_pc < 0x800F38EC {
            if v_pc >= 0x800F3038 && v_pc <= 0x800F316C { f_800f3038(p); return; }
            if v_pc >= 0x800F317C && v_pc <= 0x800F332C { f_800f317c(p); return; }
            if v_pc >= 0x800F3340 && v_pc <= 0x800F3594 { f_800f3340(p); return; }
            if v_pc >= 0x800F3628 && v_pc <= 0x800F38E8 { f_800f3628(p); return; }
        } else {
            if v_pc >= 0x800F38EC && v_pc <= 0x800F3AE4 { f_800f38ec(p); return; }
            if v_pc >= 0x800F3AEC && v_pc <= 0x800F3CD0 { f_800f3aec(p); return; }
            if v_pc >= 0x800F3CD4 && v_pc <= 0x800F3E54 { f_800f3cd4(p); return; }
            if v_pc >= 0x800F3E5C && v_pc <= 0x800F3FC8 { f_800f3e5c(p); return; }
            if v_pc >= 0x800F3FD4 && v_pc <= 0x800F3FFC { f_800f3fd4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800f2024(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2024 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F2024); return;
            }
            0x800F2028 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F2040 } else { 0x800F2034 };
            }
            0x800F2034 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F2040 } else { 0x800F203C };
            }
            0x800F203C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F203C); return;
            }
            0x800F2040 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800F2078 } else { 0x800F2054 };
            }
            0x800F2054 => {
                cyc += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000003C);
                p.r[31] = 0x800F2060;
                p.r[6] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800F2060 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.r[31] = 0x800F2078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80111314; return;
            }
            0x800F2078 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800F20B0 } else { 0x800F2088 };
            }
            0x800F2088 => {
                cyc += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000003C);
                p.r[31] = 0x800F2094;
                p.r[6] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800F2094 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.r[31] = 0x800F20AC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80111314; return;
            }
            0x800F20AC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                cur_pc = 0x800F20B0;
            }
            0x800F20B0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F20C8 => {
                cyc += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00007D00;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A99F8;
                p.r[3] = p.r[18] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x801A9A84;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4], 0u32);
                p.w32(p.r[3], 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] << 3;
                cur_pc = if b_taken { 0x800F2188 } else { 0x800F2144 };
            }
            0x800F2144 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[17] = p.r[2] << 2;
                cur_pc = 0x800F214C;
            }
            0x800F214C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                cur_pc = if b_taken { 0x800F216C } else { 0x800F2164 };
            }
            0x800F2164 => {
                cyc += 2;
                p.r[31] = 0x800F216C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F220C; return;
            }
            0x800F216C => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x800F214C } else { 0x800F2188 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F2188 => {
                cyc += 2;
                p.r[31] = 0x800F2190;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800F2288; return;
            }
            0x800F2190 => {
                cyc += 5;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w8(p.r[1].wrapping_add(0xFFFFAA3D), 0u32 as u8);
                p.r[31] = 0x800F21A4;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x800F21A4 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F21F0; return; }
                cur_pc = 0x800F21B0;
            }
            0x800F21B0 => {
                cyc += 2;
                p.r[31] = 0x800F21B8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F21B8 => {
                cyc += 7;
                p.r[4] = p.r[2];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[18];
                p.r[5] = 0x00000001;
                cur_pc = if b_taken { 0x800F21E0 } else { 0x800F21D4 };
            }
            0x800F21D4 => {
                cyc += 3;
                p.r[6] = 0x00000005;
                p.r[31] = 0x800F21E0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800F21E0 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x800F21F0; return; }
                cur_pc = 0x800F21B0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f21f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F21F0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F220C => {
                cyc += 31;
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00007D00;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x0000042C), p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000430), p.r[3]);
                p.r[3] = 0x00007D00;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000041E), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000041C), 0u32 as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F2288 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B6];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x800F22EC } else { 0x800F22B0 };
            }
            0x800F22B0 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x800F22B4;
            }
            0x800F22B4 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                cur_pc = if b_taken { 0x800F22D4 } else { 0x800F22CC };
            }
            0x800F22CC => {
                cyc += 2;
                p.r[31] = 0x800F22D4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F2308; return;
            }
            0x800F22D4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B6];
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800F22B4 } else { 0x800F22EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F22EC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F2308 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B6];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[12] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                cur_pc = if b_taken { 0x800F2408 } else { 0x800F2320 };
            }
            0x800F2320 => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B1DF2;
                p.r[13] = 0x801B1DF4;
                p.r[9] = 0x801B1DFE;
                p.r[8] = 0x00000000;
                p.r[10] = 0x801B1DF2;
                cur_pc = 0x800F2338;
            }
            0x800F2338 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[9]) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x800F23E8 } else { 0x800F2348 };
            }
            0x800F2348 => {
                cyc += 2;
                p.r[11] = p.r[8];
                p.r[3] = p.r[7] << 1;
                cur_pc = 0x800F2350;
            }
            0x800F2350 => {
                cyc += 7;
                p.r[2] = p.r[3].wrapping_add(p.r[10]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x800F23D4 } else { 0x800F236C };
            }
            0x800F236C => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[7];
                cur_pc = if b_taken { 0x800F23B4 } else { 0x800F2388 };
            }
            0x800F2388 => {
                cyc += 1;
                p.r[6] = p.r[3].wrapping_add(p.r[13]);
                cur_pc = 0x800F238C;
            }
            0x800F238C => {
                cyc += 10;
                p.r[2] = p.r[6].wrapping_add(p.r[8]);
                p.r[3] = p.r16(p.r[2]) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.w16(p.r[2], p.r[3] as u16);
                p.r[2] = (p.r8(p.r[9]) as i8 as i32) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x800F238C } else { 0x800F23B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F23B4 => {
                cyc += 8;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[11]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001DFE)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[11]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[2] as u8);
                cur_pc = 0x800F23D4;
            }
            0x800F23D4 => {
                cyc += 5;
                p.r[2] = (p.r8(p.r[9]) as i8 as i32) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] << 1;
                cur_pc = if b_taken { 0x800F2350 } else { 0x800F23E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F23E8 => {
                cyc += 8;
                p.r[9] = p.r[9].wrapping_add(0x00000018);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B6];
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[2] = if (p.r[12] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800F2338 } else { 0x800F2408 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F2408 => {
                cyc += 2;
                p.r[31] = 0x800F2410;
                p.cycles = cyc; p.pc = 0x80101A04; return;
            }
            0x800F2410 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F2420 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F2448;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x800F2448 => {
                cyc += 3;
                p.r[19] = p.r[2];
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F2518; return; }
                cur_pc = 0x800F2454;
            }
            0x800F2454 => {
                cyc += 2;
                p.r[31] = 0x800F245C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f245c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F245C => {
                cyc += 7;
                p.r[16] = p.r[2];
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[18];
                cur_pc = if b_taken { 0x800F24E0 } else { 0x800F2478 };
            }
            0x800F2478 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[18];
                cur_pc = if b_taken { 0x800F24E0 } else { 0x800F24AC };
            }
            0x800F24AC => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                cur_pc = if b_taken { 0x800F2508 } else { 0x800F24E0 };
            }
            0x800F24E0 => {
                cyc += 2;
                p.r[31] = 0x800F24E8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E971C; return;
            }
            0x800F24E8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F24F4;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800F24F4 => {
                cyc += 2;
                p.r[31] = 0x800F24FC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800F24FC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F2508;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800F2508 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F2454; return; }
                cur_pc = 0x800F2518;
            }
            0x800F2518 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F253C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800F2568 } else { 0x800F254C };
            }
            0x800F254C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] ^ p.r[5];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800F2568;
            }
            0x800F2568 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F2594 } else { 0x800F2578 };
            }
            0x800F2578 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                cur_pc = if b_taken { 0x800F2594 } else { 0x800F2590 };
            }
            0x800F2590 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F2594;
            }
            0x800F2594 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F25C0 } else { 0x800F25A4 };
            }
            0x800F25A4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                cur_pc = if b_taken { 0x800F25C0 } else { 0x800F25BC };
            }
            0x800F25BC => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F25C0;
            }
            0x800F25C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F25EC } else { 0x800F25D0 };
            }
            0x800F25D0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                cur_pc = if b_taken { 0x800F25EC } else { 0x800F25E8 };
            }
            0x800F25E8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F25EC;
            }
            0x800F25EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F25F4 => {
                cyc += 11;
                p.r[10] = p.r[4];
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[8] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[8] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x800F26D4; return; }
                cur_pc = 0x800F2620;
            }
            0x800F2620 => {
                cyc += 12;
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B042A;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x801B0428;
                p.r[6] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = 0x801B0426;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x801B0424;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[9] = p.r[2];
                cur_pc = 0x800F2650;
            }
            0x800F2650 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[9]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[10];
                p.cycles = cyc; p.pc = if b_taken { 0x800F26A8 } else { 0x800F2668 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2668(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2668 => {
                cyc += 16;
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[4], p.r[2] as u16);
                p.r[2] = p.r16(p.r[6]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r16(p.r[7]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[7], p.r[2] as u16);
                cur_pc = 0x800F26A8;
            }
            0x800F26A8 => {
                cyc += 11;
                p.r[7] = p.r[7].wrapping_add(0x0000001C);
                p.r[6] = p.r[6].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x0000001C);
                if b_taken { p.cycles = cyc; p.pc = 0x800F2650; return; }
                cur_pc = 0x800F26D4;
            }
            0x800F26D4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F26DC => {
                cyc += 10;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 3;
                cur_pc = if b_taken { 0x800F2770 } else { 0x800F2704 };
            }
            0x800F2704 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[6] = p.r[2] << 2;
                cur_pc = 0x800F270C;
            }
            0x800F270C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x800F2754 } else { 0x800F2724 };
            }
            0x800F2724 => {
                cyc += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[5] as u16);
                cur_pc = 0x800F2754;
            }
            0x800F2754 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x800F270C } else { 0x800F2770 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F2770 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F2778 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[5];
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800F27C4 } else { 0x800F27B0 };
            }
            0x800F27B0 => {
                cyc += 5;
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[20] = p.r[19].wrapping_add(0x0000014C);
                p.r[21] = p.r[19].wrapping_add(0x000005A4);
                p.r[23] = p.r[19].wrapping_add(0x0000009C);
                cur_pc = 0x800F27EC;
            }
            0x800F27C4 => {
                cyc += 9;
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000576)) as u32;
                p.r[20] = p.r[19].wrapping_add(0x000004FC);
                p.r[21] = p.r[19].wrapping_add(0x000005E4);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[19].wrapping_add(0x0000006C);
                cur_pc = if b_taken { 0x800F27EC } else { 0x800F27E8 };
            }
            0x800F27E8 => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x0000007E), 0u32 as u8);
                cur_pc = 0x800F27EC;
            }
            0x800F27EC => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2808 } else { 0x800F2804 };
            }
            0x800F2804 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F2808;
            }
            0x800F2808 => {
                cyc += 2;
                p.r[31] = 0x800F2810;
                p.r[18] = p.r[18] | 0x851F;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2810 => {
                cyc += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x800F28A0 } else { 0x800F2858 };
            }
            0x800F2858 => {
                cyc += 2;
                p.r[31] = 0x800F2860;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2860 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[16] = p.r[3] << 5;
                cur_pc = 0x800F28BC;
            }
            0x800F28A0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = p.r[2];
                cur_pc = if b_taken { 0x800F28BC } else { 0x800F28B8 };
            }
            0x800F28B8 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F28BC;
            }
            0x800F28BC => {
                cyc += 2;
                p.r[31] = 0x800F28C4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F28C4 => {
                cyc += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F2910; return; }
                cur_pc = 0x800F290C;
            }
            0x800F290C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F290C); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2910(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2910 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F2928 } else { 0x800F291C };
            }
            0x800F291C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F2928 } else { 0x800F2924 };
            }
            0x800F2924 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F2924); return;
            }
            0x800F2928 => {
                cyc += 4;
                p.r[18] = p.lo;
                                let b_taken = (p.r[18] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2988 } else { 0x800F2938 };
            }
            0x800F2938 => {
                cyc += 2;
                p.r[31] = 0x800F2940;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2940 => {
                cyc += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F29D4 } else { 0x800F2964 };
            }
            0x800F2964 => {
                cyc += 2;
                p.r[31] = 0x800F296C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F296C => {
                cyc += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800F29D4;
            }
            0x800F2988 => {
                cyc += 2;
                p.r[31] = 0x800F2990;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2990 => {
                cyc += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F29D4 } else { 0x800F29B4 };
            }
            0x800F29B4 => {
                cyc += 2;
                p.r[31] = 0x800F29BC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F29BC => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F29D4;
            }
            0x800F29D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F2A60; return; }
                cur_pc = 0x800F29E4;
            }
            0x800F29E4 => {
                cyc += 2;
                p.r[31] = 0x800F29EC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F29EC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x800F2A00 } else { 0x800F29F8 };
            }
            0x800F29F8 => {
                cyc += 2;
                p.r[31] = 0x800F2A00;
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x800F2A00 => {
                cyc += 2;
                p.r[31] = 0x800F2A08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F2A08 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800F2A24 } else { 0x800F2A14 };
            }
            0x800F2A14 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000020);
                p.r[31] = 0x800F2A20;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800F2A20 => {
                cyc += 1;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = 0x800F2A24;
            }
            0x800F2A24 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000006;
                cur_pc = if b_taken { 0x800F2A3C } else { 0x800F2A2C };
            }
            0x800F2A2C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F2A4C } else { 0x800F2A3C };
            }
            0x800F2A3C => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800F2A4C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F2A4C => {
                cyc += 5;
                p.r[4] = p.r[19];
                p.r[5] = p.r[22] & 0xFF;
                p.r[6] = 0x00000004;
                p.r[31] = 0x800F2A60;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2a60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2A60 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F2AEC } else { 0x800F2A74 };
            }
            0x800F2A74 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2A80;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F2A80 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2A8C } else { 0x800F2A88 };
            }
            0x800F2A88 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F2A8C;
            }
            0x800F2A8C => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2AA0 } else { 0x800F2A9C };
            }
            0x800F2A9C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F2AA0;
            }
            0x800F2AA0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800F2AE0 } else { 0x800F2AB4 };
            }
            0x800F2AB4 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F2B50 } else { 0x800F2AD8 };
            }
            0x800F2AD8 => {
                cyc += 2;
                cur_pc = 0x800F2B7C;
            }
            0x800F2AE0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                cur_pc = 0x800F2B78;
            }
            0x800F2AEC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2AF8;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F2AF8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2B04 } else { 0x800F2B00 };
            }
            0x800F2B00 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F2B04;
            }
            0x800F2B04 => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2B18 } else { 0x800F2B14 };
            }
            0x800F2B14 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F2B18;
            }
            0x800F2B18 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800F2B6C } else { 0x800F2B2C };
            }
            0x800F2B2C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F2B7C } else { 0x800F2B50 };
            }
            0x800F2B50 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                cur_pc = 0x800F2B7C;
            }
            0x800F2B6C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                cur_pc = 0x800F2B78;
            }
            0x800F2B78 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x800F2B7C;
            }
            0x800F2B7C => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2B98 } else { 0x800F2B94 };
            }
            0x800F2B94 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F2B98;
            }
            0x800F2B98 => {
                cyc += 2;
                p.r[31] = 0x800F2BA0;
                p.r[19] = p.r[19] | 0x851F;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2BA0 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F2C60 } else { 0x800F2BE0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2be0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2BE0 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2BFC } else { 0x800F2BF8 };
            }
            0x800F2BF8 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F2BFC;
            }
            0x800F2BFC => {
                cyc += 2;
                p.r[31] = 0x800F2C04;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2C04 => {
                cyc += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x800F2CA8 } else { 0x800F2C4C };
            }
            0x800F2C4C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F2CA8 } else { 0x800F2C60 };
            }
            0x800F2C60 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2C78 } else { 0x800F2C74 };
            }
            0x800F2C74 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F2C78;
            }
            0x800F2C78 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2C84 } else { 0x800F2C80 };
            }
            0x800F2C80 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F2C84;
            }
            0x800F2C84 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F2DC4 } else { 0x800F2C90 };
            }
            0x800F2C90 => {
                cyc += 6;
                p.w8(p.r[23].wrapping_add(0x00000012), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000030), 0u32);
                p.w16(p.r[20].wrapping_add(0x00000020), 0u32 as u16);
                cur_pc = 0x800F2DC4;
            }
            0x800F2CA8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2CB4;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F2CB4 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2CD8 } else { 0x800F2CD4 };
            }
            0x800F2CD4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F2CD8;
            }
            0x800F2CD8 => {
                cyc += 20;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F2D8C } else { 0x800F2D28 };
            }
            0x800F2D28 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F2D64 } else { 0x800F2D3C };
            }
            0x800F2D3C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800F2D88;
            }
            0x800F2D64 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800F2D88;
            }
            0x800F2D88 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800F2D8C;
            }
            0x800F2D8C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[23].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F2DC0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F2DC0 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                cur_pc = 0x800F2DC4;
            }
            0x800F2DC4 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F2DF4 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x800F2E40; return; }
                cur_pc = 0x800F2E2C;
            }
            0x800F2E2C => {
                cyc += 5;
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[20] = p.r[19].wrapping_add(0x0000014C);
                p.r[21] = p.r[19].wrapping_add(0x000005A4);
                p.r[22] = p.r[19].wrapping_add(0x0000009C);
                p.cycles = cyc; p.pc = 0x800F2E68; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2e40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F2E40 => {
                cyc += 9;
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000576)) as u32;
                p.r[20] = p.r[19].wrapping_add(0x000004FC);
                p.r[21] = p.r[19].wrapping_add(0x000005E4);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[19].wrapping_add(0x0000006C);
                cur_pc = if b_taken { 0x800F2E68 } else { 0x800F2E64 };
            }
            0x800F2E64 => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x0000008C), 0u32 as u8);
                cur_pc = 0x800F2E68;
            }
            0x800F2E68 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F2E84 } else { 0x800F2E80 };
            }
            0x800F2E80 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F2E84;
            }
            0x800F2E84 => {
                cyc += 2;
                p.r[31] = 0x800F2E8C;
                p.r[18] = p.r[18] | 0x851F;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2E8C => {
                cyc += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x800F2F1C } else { 0x800F2ED4 };
            }
            0x800F2ED4 => {
                cyc += 2;
                p.r[31] = 0x800F2EDC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2EDC => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[16] = p.r[3] << 5;
                cur_pc = 0x800F2F38;
            }
            0x800F2F1C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = p.r[2];
                cur_pc = if b_taken { 0x800F2F38 } else { 0x800F2F34 };
            }
            0x800F2F34 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F2F38;
            }
            0x800F2F38 => {
                cyc += 2;
                p.r[31] = 0x800F2F40;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2F40 => {
                cyc += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800F2F8C } else { 0x800F2F88 };
            }
            0x800F2F88 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F2F88); return;
            }
            0x800F2F8C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F2FA4 } else { 0x800F2F98 };
            }
            0x800F2F98 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F2FA4 } else { 0x800F2FA0 };
            }
            0x800F2FA0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F2FA0); return;
            }
            0x800F2FA4 => {
                cyc += 4;
                p.r[18] = p.lo;
                                let b_taken = (p.r[18] as i32) >= 0;
                cur_pc = if b_taken { 0x800F3004 } else { 0x800F2FB4 };
            }
            0x800F2FB4 => {
                cyc += 2;
                p.r[31] = 0x800F2FBC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2FBC => {
                cyc += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3050; return; }
                cur_pc = 0x800F2FE0;
            }
            0x800F2FE0 => {
                cyc += 2;
                p.r[31] = 0x800F2FE8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F2FE8 => {
                cyc += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800F3050; return;
            }
            0x800F3004 => {
                cyc += 2;
                p.r[31] = 0x800F300C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F300C => {
                cyc += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3050; return; }
                cur_pc = 0x800F3030;
            }
            0x800F3030 => {
                cyc += 2;
                p.r[31] = 0x800F3038;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3038(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3038 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F3050;
            }
            0x800F3050 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F30B0 } else { 0x800F3060 };
            }
            0x800F3060 => {
                cyc += 2;
                p.r[31] = 0x800F3068;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3068 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x800F307C } else { 0x800F3074 };
            }
            0x800F3074 => {
                cyc += 2;
                p.r[31] = 0x800F307C;
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x800F307C => {
                cyc += 2;
                p.r[31] = 0x800F3084;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3084 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800F30A0 } else { 0x800F3090 };
            }
            0x800F3090 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000020);
                p.r[31] = 0x800F309C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800F309C => {
                cyc += 1;
                p.r[4] = p.r[19];
                cur_pc = 0x800F30A0;
            }
            0x800F30A0 => {
                cyc += 4;
                p.r[5] = p.r[23] & 0xFF;
                p.r[6] = 0x00000004;
                p.r[31] = 0x800F30B0;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800F30B0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[31] = 0x800F30BC;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F30BC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F30C8 } else { 0x800F30C4 };
            }
            0x800F30C4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F30C8;
            }
            0x800F30C8 => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F30DC } else { 0x800F30D8 };
            }
            0x800F30D8 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F30DC;
            }
            0x800F30DC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800F3130 } else { 0x800F30F0 };
            }
            0x800F30F0 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3140 } else { 0x800F3114 };
            }
            0x800F3114 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                cur_pc = 0x800F3140;
            }
            0x800F3130 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                cur_pc = 0x800F3140;
            }
            0x800F3140 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F31CC; return; }
                cur_pc = 0x800F3154;
            }
            0x800F3154 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F3160;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F3160 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F316C } else { 0x800F3168 };
            }
            0x800F3168 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F316C;
            }
            0x800F316C => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F3180 } else { 0x800F317C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f317c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F317C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F3180;
            }
            0x800F3180 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800F31C0 } else { 0x800F3194 };
            }
            0x800F3194 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3230 } else { 0x800F31B8 };
            }
            0x800F31B8 => {
                cyc += 2;
                cur_pc = 0x800F325C;
            }
            0x800F31C0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                cur_pc = 0x800F3258;
            }
            0x800F31CC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F31D8;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F31D8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F31E4 } else { 0x800F31E0 };
            }
            0x800F31E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F31E4;
            }
            0x800F31E4 => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F31F8 } else { 0x800F31F4 };
            }
            0x800F31F4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F31F8;
            }
            0x800F31F8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800F324C } else { 0x800F320C };
            }
            0x800F320C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F325C } else { 0x800F3230 };
            }
            0x800F3230 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                cur_pc = 0x800F325C;
            }
            0x800F324C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                cur_pc = 0x800F3258;
            }
            0x800F3258 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x800F325C;
            }
            0x800F325C => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F3278 } else { 0x800F3274 };
            }
            0x800F3274 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F3278;
            }
            0x800F3278 => {
                cyc += 2;
                p.r[31] = 0x800F3280;
                p.r[19] = p.r[19] | 0x851F;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F3280 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3340; return; }
                cur_pc = 0x800F32C0;
            }
            0x800F32C0 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800F32DC } else { 0x800F32D8 };
            }
            0x800F32D8 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800F32DC;
            }
            0x800F32DC => {
                cyc += 2;
                p.r[31] = 0x800F32E4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F32E4 => {
                cyc += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3388; return; }
                cur_pc = 0x800F332C;
            }
            0x800F332C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F3388 } else { 0x800F3340 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3340(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3340 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F3358 } else { 0x800F3354 };
            }
            0x800F3354 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F3358;
            }
            0x800F3358 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F3364 } else { 0x800F3360 };
            }
            0x800F3360 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F3364;
            }
            0x800F3364 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F34A4 } else { 0x800F3370 };
            }
            0x800F3370 => {
                cyc += 6;
                p.w8(p.r[22].wrapping_add(0x00000020), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x0000002C), 0u32);
                p.w16(p.r[20].wrapping_add(0x00000020), 0u32 as u16);
                cur_pc = 0x800F34A4;
            }
            0x800F3388 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[31] = 0x800F3394;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F3394 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000004A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F33B8 } else { 0x800F33B4 };
            }
            0x800F33B4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F33B8;
            }
            0x800F33B8 => {
                cyc += 20;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F346C } else { 0x800F3408 };
            }
            0x800F3408 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F3444 } else { 0x800F341C };
            }
            0x800F341C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800F3468;
            }
            0x800F3444 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800F3468;
            }
            0x800F3468 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800F346C;
            }
            0x800F346C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[22].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F34A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F34A0 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                cur_pc = 0x800F34A4;
            }
            0x800F34A4 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F34D4 => {
                cyc += 48;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000020), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000060), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000068), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000063), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000062), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000A8), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000B0), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000AB), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000AA), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F0), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F3), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F2), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000003C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000114), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000003E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CE), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000116), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000070), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000B8), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000100), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w16(p.r[4].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000036), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000040), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x000000A4), 0u32);
                p.w16(p.r[4].wrapping_add(0x00000076), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000078), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x000000EC), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000BE), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000C2), 0u32 as u16);
                cur_pc = 0x800F3594;
            }
            0x800F3594 => {
                cyc += 37;
                p.w16(p.r[4].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CA), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000C6), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000D0), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x00000134), 0u32);
                p.w16(p.r[4].wrapping_add(0x00000106), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000010A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000108), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000112), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000010E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000118), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000022), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000019), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000044), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002C), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w16(p.r[4].wrapping_add(0x0000006A), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000061), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000072), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000074), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x000000A4), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000B2), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x000000A9), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x000000D4), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000BC), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x000000EC), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000FA), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x000000F1), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000011C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000102), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000104), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x00000134), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3628(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3628 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000028), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000070), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000B8), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000100), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[31] = 0x800F3660;
                p.cycles = cyc; p.pc = 0x800F3670; return;
            }
            0x800F3660 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F3670 => {
                cyc += 42;
                p.w32(p.r[4].wrapping_add(0x0000005C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x000000EC), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000134), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000CC), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x00000114), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000CE), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x00000116), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F3718 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AAAC9;
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r8(p.r[2]) as u32;
                p.r[31] = 0x800F3750;
                p.r[16] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F3750 => {
                cyc += 21;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[16], p.r[3]);
                p.r[16] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = 0x51EB851F;
                p.op_mult(p.r[16], p.r[2]);
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F37A4 => {
                cyc += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B2B28;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F37B4 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.r[7] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = p.r[5];
                p.r[6] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                cur_pc = if b_taken { 0x800F3800 } else { 0x800F37D4 };
            }
            0x800F37D4 => {
                cyc += 11;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x0000044A)) as u32;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x0000044B)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x0000044C)) as u32;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000049C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000004A0));
                p.r[8] = p.r32(p.r[7].wrapping_add(0x000004DC));
                p.r[9] = p.r32(p.r[7].wrapping_add(0x000004E0));
                p.r[10] = p.r32(p.r[7].wrapping_add(0x000004B4));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000004B8));
                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x800F3828;
            }
            0x800F3800 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x0000044D)) as u32;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x0000044E)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x0000044F)) as u32;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000004A4));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000004A8));
                p.r[8] = p.r32(p.r[7].wrapping_add(0x000004E4));
                p.r[9] = p.r32(p.r[7].wrapping_add(0x000004E8));
                p.r[10] = p.r32(p.r[7].wrapping_add(0x000004BC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000004C0));
                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x800F3828;
            }
            0x800F3828 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3934; return; }
                cur_pc = 0x800F3830;
            }
            0x800F3830 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x800F3898 } else { 0x800F3838 };
            }
            0x800F3838 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x800F3868 } else { 0x800F3864 };
            }
            0x800F3864 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3864); return;
            }
            0x800F3868 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F3880 } else { 0x800F3874 };
            }
            0x800F3874 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F3880 } else { 0x800F387C };
            }
            0x800F387C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F387C); return;
            }
            0x800F3880 => {
                cyc += 6;
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[17], p.r[3]);
                cur_pc = 0x800F389C;
            }
            0x800F3898 => {
                cyc += 1;
                p.w32(p.r[17], 0u32);
                cur_pc = 0x800F389C;
            }
            0x800F389C => {
                cyc += 2;
                let b_taken = p.r[6] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F394C; return; }
                cur_pc = 0x800F38A4;
            }
            0x800F38A4 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x800F38D4 } else { 0x800F38D0 };
            }
            0x800F38D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F38D0); return;
            }
            0x800F38D4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F38EC; return; }
                cur_pc = 0x800F38E0;
            }
            0x800F38E0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800F38EC; return; }
                cur_pc = 0x800F38E8;
            }
            0x800F38E8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F38E8); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f38ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F38EC => {
                cyc += 8;
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F3910 } else { 0x800F390C };
            }
            0x800F390C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F3910;
            }
            0x800F3910 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F391C } else { 0x800F3918 };
            }
            0x800F3918 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F391C;
            }
            0x800F391C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F394C } else { 0x800F3928 };
            }
            0x800F3928 => {
                cyc += 3;
                p.w32(p.r[17], 0u32);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800F3970;
            }
            0x800F3934 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F3958 } else { 0x800F393C };
            }
            0x800F393C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[10]);
                p.w32(p.r[17], p.r[2]);
                cur_pc = 0x800F394C;
            }
            0x800F394C => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800F3970;
            }
            0x800F3958 => {
                cyc += 6;
                p.w32(p.r[17], 0u32);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800F3970;
            }
            0x800F3970 => {
                cyc += 8;
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000488)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[16];
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800F3990;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800F3990 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800F39B8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F39B8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F39D0 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800F3A20 } else { 0x800F3A0C };
            }
            0x800F3A0C => {
                cyc += 5;
                p.r[22] = p.r[20].wrapping_add(0x0000009C);
                p.r[30] = p.r[20].wrapping_add(0x000006DC);
                p.r[18] = p.r[20].wrapping_add(0x000005A4);
                p.r[17] = p.r[20].wrapping_add(0x0000014C);
                cur_pc = 0x800F3A30;
            }
            0x800F3A20 => {
                cyc += 4;
                p.r[22] = p.r[20].wrapping_add(0x0000006C);
                p.r[30] = p.r[20].wrapping_add(0x0000071C);
                p.r[18] = p.r[20].wrapping_add(0x000005E4);
                p.r[17] = p.r[20].wrapping_add(0x000004FC);
                cur_pc = 0x800F3A30;
            }
            0x800F3A30 => {
                cyc += 4;
                p.w8(p.r[22].wrapping_add(0x00000014), 0u32 as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000098));
                p.r[31] = 0x800F3A40;
                p.r[21] = 0x00007FFF;
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800F3A40 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[19] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3E10; return; }
                cur_pc = 0x800F3A4C;
            }
            0x800F3A4C => {
                cyc += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3A84;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F3A84 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3B20; return; }
                cur_pc = 0x800F3AA0;
            }
            0x800F3AA0 => {
                cyc += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3AD8 } else { 0x800F3AD4 };
            }
            0x800F3AD4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3AD4); return;
            }
            0x800F3AD8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3AF0; return; }
                cur_pc = 0x800F3AE4;
            }
            0x800F3AE4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800F3AF0 } else { 0x800F3AEC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3aec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3AEC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3AEC); return;
            }
            0x800F3AF0 => {
                cyc += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < 32767 { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3B24 } else { 0x800F3B18 };
            }
            0x800F3B18 => {
                cyc += 2;
                p.r[21] = p.r[5];
                cur_pc = 0x800F3B24;
            }
            0x800F3B20 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000030), 0u32 as u16);
                cur_pc = 0x800F3B24;
            }
            0x800F3B24 => {
                cyc += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A0));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3B5C;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F3B5C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F3BF8 } else { 0x800F3B78 };
            }
            0x800F3B78 => {
                cyc += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3BB0 } else { 0x800F3BAC };
            }
            0x800F3BAC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3BAC); return;
            }
            0x800F3BB0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F3BC8 } else { 0x800F3BBC };
            }
            0x800F3BBC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F3BC8 } else { 0x800F3BC4 };
            }
            0x800F3BC4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3BC4); return;
            }
            0x800F3BC8 => {
                cyc += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000078), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3BFC } else { 0x800F3BF0 };
            }
            0x800F3BF0 => {
                cyc += 2;
                p.r[21] = p.r[5];
                cur_pc = 0x800F3BFC;
            }
            0x800F3BF8 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000078), 0u32 as u16);
                cur_pc = 0x800F3BFC;
            }
            0x800F3BFC => {
                cyc += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E4));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E8));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3C34;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F3C34 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F3CD0 } else { 0x800F3C50 };
            }
            0x800F3C50 => {
                cyc += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3C88 } else { 0x800F3C84 };
            }
            0x800F3C84 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3C84); return;
            }
            0x800F3C88 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F3CA0 } else { 0x800F3C94 };
            }
            0x800F3C94 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F3CA0 } else { 0x800F3C9C };
            }
            0x800F3C9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3C9C); return;
            }
            0x800F3CA0 => {
                cyc += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x000000C0), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3CD4; return; }
                cur_pc = 0x800F3CC8;
            }
            0x800F3CC8 => {
                cyc += 2;
                p.r[21] = p.r[5];
                p.cycles = cyc; p.pc = 0x800F3CD4; return;
            }
            0x800F3CD0 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x000000C0), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800F3CD4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3cd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3CD4 => {
                cyc += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000012C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000130));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3D0C;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F3D0C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F3DA8 } else { 0x800F3D28 };
            }
            0x800F3D28 => {
                cyc += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3D60 } else { 0x800F3D5C };
            }
            0x800F3D5C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3D5C); return;
            }
            0x800F3D60 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F3D78 } else { 0x800F3D6C };
            }
            0x800F3D6C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F3D78 } else { 0x800F3D74 };
            }
            0x800F3D74 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F3D74); return;
            }
            0x800F3D78 => {
                cyc += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000108), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3DAC } else { 0x800F3DA0 };
            }
            0x800F3DA0 => {
                cyc += 2;
                p.r[21] = p.r[5];
                cur_pc = 0x800F3DAC;
            }
            0x800F3DA8 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000108), 0u32 as u16);
                cur_pc = 0x800F3DAC;
            }
            0x800F3DAC => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800F3E0C } else { 0x800F3DB4 };
            }
            0x800F3DB4 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F3DC0;
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800F3DC0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x800F3E10 } else { 0x800F3DCC };
            }
            0x800F3DCC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3DF4 } else { 0x800F3DDC };
            }
            0x800F3DDC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F3DE8;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F3DE8 => {
                cyc += 3;
                p.r[19] = p.r[2].wrapping_add(0x0000009C);
                p.r[16] = p.r[2].wrapping_add(0x0000014C);
                cur_pc = 0x800F3E14;
            }
            0x800F3DF4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F3E00;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F3E00 => {
                cyc += 3;
                p.r[19] = p.r[2].wrapping_add(0x0000006C);
                p.r[16] = p.r[2].wrapping_add(0x000004FC);
                cur_pc = 0x800F3E14;
            }
            0x800F3E0C => {
                cyc += 1;
                p.r[19] = 0x00000000;
                cur_pc = 0x800F3E10;
            }
            0x800F3E10 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x800F3E14;
            }
            0x800F3E14 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F3EC0; return; }
                cur_pc = 0x800F3E24;
            }
            0x800F3E24 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x800F3EC0; return; }
                cur_pc = 0x800F3E4C;
            }
            0x800F3E4C => {
                cyc += 2;
                p.r[31] = 0x800F3E54;
                p.r[5] = p.r[23] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F3F20; return;
            }
            0x800F3E54 => {
                cyc += 2;
                p.r[31] = 0x800F3E5C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3e5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3E5C => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xF;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[30].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800F3E74 } else { 0x800F3E6C };
            }
            0x800F3E6C => {
                cyc += 2;
                p.r[31] = 0x800F3E74;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111538; return;
            }
            0x800F3E74 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                cur_pc = if b_taken { 0x800F3EC0 } else { 0x800F3E7C };
            }
            0x800F3E7C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F3EC0 } else { 0x800F3E8C };
            }
            0x800F3E8C => {
                cyc += 2;
                p.r[31] = 0x800F3E94;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800F3E94 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3EC0 } else { 0x800F3EA0 };
            }
            0x800F3EA0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F3EC0 } else { 0x800F3EB0 };
            }
            0x800F3EB0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x000000A4), p.r[2]);
                cur_pc = 0x800F3EC0;
            }
            0x800F3EC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F3EEC } else { 0x800F3ED0 };
            }
            0x800F3ED0 => {
                cyc += 6;
                p.w16(p.r[18].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000078), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000108), 0u32 as u16);
                let b_taken = p.r[19] == 0u32;
                cur_pc = if b_taken { 0x800F3EEC } else { 0x800F3EE8 };
            }
            0x800F3EE8 => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x00000015), 0u32 as u8);
                cur_pc = 0x800F3EEC;
            }
            0x800F3EEC => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F3F20 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x800F3F3C } else { 0x800F3F34 };
            }
            0x800F3F34 => {
                cyc += 2;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                cur_pc = 0x800F3F40;
            }
            0x800F3F3C => {
                cyc += 1;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                cur_pc = 0x800F3F40;
            }
            0x800F3F40 => {
                cyc += 2;
                p.r[31] = 0x800F3F48;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3F48 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800F3F60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3F60 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800F3F78;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3F78 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                cur_pc = if b_taken { 0x800F3F98 } else { 0x800F3F90 };
            }
            0x800F3F90 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x800F3F98;
            }
            0x800F3F98 => {
                cyc += 2;
                p.r[31] = 0x800F3FA0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x800F3FB4; return;
            }
            0x800F3FA0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F3FB4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800F3FC8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3FC8 => {
                cyc += 3;
                p.r[4] = p.r[2] & 0x3;
                p.r[31] = 0x800F3FD4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3fd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F3FD4 => {
                cyc += 2;
                p.r[31] = 0x800F3FDC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F3FDC => {
                cyc += 4;
                p.r[3] = p.r[2] & 0xF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F4028; return; }
                cur_pc = 0x800F3FEC;
            }
            0x800F3FEC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4004; return; }
                cur_pc = 0x800F3FF4;
            }
            0x800F3FF4 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800F4018; return; }
                cur_pc = 0x800F3FFC;
            }
            0x800F3FFC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F4044; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

