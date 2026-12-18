// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80148B88 {
        if v_pc >= 0x80148014 && v_pc <= 0x801481BC { f_80148014(p); return; }
        if v_pc >= 0x801481C0 && v_pc <= 0x80148308 { f_801481c0(p); return; }
        if v_pc >= 0x80148324 && v_pc <= 0x80148408 { f_80148324(p); return; }
        if v_pc >= 0x80148410 && v_pc <= 0x80148510 { f_80148410(p); return; }
        if v_pc >= 0x80148518 && v_pc <= 0x80148654 { f_80148518(p); return; }
        if v_pc >= 0x80148660 && v_pc <= 0x80148804 { f_80148660(p); return; }
        if v_pc >= 0x8014880C && v_pc <= 0x80148990 { f_8014880c(p); return; }
        if v_pc >= 0x80148998 && v_pc <= 0x80148B80 { f_80148998(p); return; }
    } else {
        if v_pc < 0x801492F4 {
            if v_pc >= 0x80148B88 && v_pc <= 0x80148D94 { f_80148b88(p); return; }
            if v_pc >= 0x80148DA4 && v_pc <= 0x80148F98 { f_80148da4(p); return; }
            if v_pc >= 0x80148F9C && v_pc <= 0x80149120 { f_80148f9c(p); return; }
            if v_pc >= 0x80149130 && v_pc <= 0x801492E4 { f_80149130(p); return; }
        } else {
            if v_pc >= 0x801492F4 && v_pc <= 0x80149554 { f_801492f4(p); return; }
            if v_pc >= 0x8014955C && v_pc <= 0x80149704 { f_8014955c(p); return; }
            if v_pc >= 0x801497C4 && v_pc <= 0x80149A30 { f_801497c4(p); return; }
            if v_pc >= 0x80149A54 && v_pc <= 0x80149D48 { f_80149a54(p); return; }
            if v_pc >= 0x80149D50 && v_pc <= 0x80149FD8 { f_80149d50(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80148014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148014 => {
                cyc += 8;
                p.r[8] = 0x80000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = 0x0FFFFFFF;
                p.r[7] = 0x40000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F968];
                                p.r[4] = p.r[2].wrapping_add(p.r[5]);
                cur_pc = 0x80148034;
            }
            0x80148034 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & p.r[6];
                cur_pc = if b_taken { 0x80148084 } else { 0x80148048 };
            }
            0x80148048 => {
                cyc += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F967];
                p.r[2] = p.r[2] | p.r[7];
                p.w32(p.r[4], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F967, p.r[9]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[9] = p.r[9].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                let b_taken = (p.r[9] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x80148034 } else { 0x80148084 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148084 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014808C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F966];
                p.r[6] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x801480F0 } else { 0x801480A4 };
            }
            0x801480A4 => {
                cyc += 6;
                p.r[9] = 0x40000000;
                p.r[2] = 0x80000000;
                p.r[8] = p.r[4] | p.r[2];
                p.r[7] = p.r[3];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F968];
                cur_pc = 0x801480BC;
            }
            0x801480BC => {
                cyc += 6;
                                p.r[3] = p.r32(p.r[5]);
                                p.r[2] = p.r[3] & p.r[9];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801480F0 } else { 0x801480D4 };
            }
            0x801480D4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[4];
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x801480E4 } else { 0x801480DC };
            }
            0x801480DC => {
                cyc += 2;
                p.w32(p.r[5], p.r[8]);
                cur_pc = 0x801480F0;
            }
            0x801480E4 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x801480BC } else { 0x801480F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801480F0 => {
                cyc += 2;
                p.r[31] = 0x801480F8;
                p.cycles = cyc; p.pc = 0x80147D8C; return;
            }
            0x801480F8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148108 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0x00070000;
                p.r[2] = 0x0007F000;
                p.r[2] = if p.r[2] < p.r[16] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x80148130 } else { 0x80148128 };
            }
            0x80148128 => {
                cyc += 2;
                p.r[16] = 0x00070000;
                p.r[16] = 0x0007F000;
                cur_pc = 0x80148130;
            }
            0x80148130 => {
                cyc += 2;
                p.r[31] = 0x80148138;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801479F8; return;
            }
            0x80148138 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F844];
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x80148154 } else { 0x8014814C };
            }
            0x8014814C => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F843, 0u32);
                cur_pc = 0x80148154;
            }
            0x80148154 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148168 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80148184;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80147B30; return;
            }
            0x80148184 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F836, 0, p.r[2] as u16);
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801481A4 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801481BC } else { 0x801481AC };
            }
            0x801481AC => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801481C0; return; }
                cur_pc = 0x801481B4;
            }
            0x801481B4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801481C0; return;
            }
            0x801481BC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801481C0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801481c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801481C0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84E, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F83D, p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801481D8 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F84E];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[2] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x80148210 } else { 0x801481FC };
            }
            0x801481FC => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F843];
                                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x80148218 } else { 0x80148210 };
            }
            0x80148210 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80148268;
            }
            0x80148218 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F864];
                p.r[31] = 0x80148228;
                p.cycles = cyc; p.pc = 0x80148280; return;
            }
            0x80148228 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[16];
                cur_pc = if b_taken { 0x80148258 } else { 0x80148230 };
            }
            0x80148230 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80148260 } else { 0x80148238 };
            }
            0x80148238 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F864];
                p.r[31] = 0x80148248;
                p.cycles = cyc; p.pc = 0x80148280; return;
            }
            0x80148248 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80148238 } else { 0x80148250 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148250 => {
                cyc += 2;
                cur_pc = 0x80148260;
            }
            0x80148258 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x80148268 } else { 0x80148260 };
            }
            0x80148260 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F843, p.r[2]);
                cur_pc = 0x80148268;
            }
            0x80148268 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148280 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000000B;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148290 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x801482AC } else { 0x8014829C };
            }
            0x8014829C => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F843, 0u32);
                cur_pc = 0x801482B4;
            }
            0x801482AC => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F843, p.r[2]);
                cur_pc = 0x801482B4;
            }
            0x801482B4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801482BC => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F843];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801482CC => {
                cyc += 5;
                p.r[8] = p.r32(p.r[4]);
                                p.r[9] = if p.r[8] < 0x00000001 { 1 } else { 0 };
                let b_taken = p.r[9] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                cur_pc = if b_taken { 0x801482F4 } else { 0x801482E0 };
            }
            0x801482E0 => {
                cyc += 3;
                p.r[2] = p.r[8] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0x4;
                if b_taken { p.cycles = cyc; p.pc = 0x801483A8; return; }
                cur_pc = 0x801482EC;
            }
            0x801482EC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014835C; return; }
                cur_pc = 0x801482F4;
            }
            0x801482F4 => {
                cyc += 5;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8014835C; return; }
                cur_pc = 0x80148308;
            }
            0x80148308 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D0DE0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148324(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148324 => {
                cyc += 2;
                p.r[5] = 0x00008000;
                cur_pc = 0x80148364;
            }
            0x8014832C => {
                cyc += 2;
                p.r[5] = 0x00009000;
                cur_pc = 0x80148364;
            }
            0x80148334 => {
                cyc += 2;
                p.r[5] = 0x0000A000;
                cur_pc = 0x80148364;
            }
            0x8014833C => {
                cyc += 2;
                p.r[5] = 0x0000B000;
                cur_pc = 0x80148364;
            }
            0x80148344 => {
                cyc += 2;
                p.r[5] = 0x0000C000;
                cur_pc = 0x80148364;
            }
            0x8014834C => {
                cyc += 2;
                p.r[5] = 0x0000D000;
                cur_pc = 0x80148364;
            }
            0x80148354 => {
                cyc += 2;
                p.r[5] = 0x0000E000;
                cur_pc = 0x80148364;
            }
            0x8014835C => {
                cyc += 2;
                p.r[7] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[5] = 0x00000000;
                cur_pc = 0x80148364;
            }
            0x80148364 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[7] & 0x7FFF;
                cur_pc = if b_taken { 0x80148398 } else { 0x8014836C };
            }
            0x8014836C => {
                cyc += 5;
                p.r[6] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6];
                cur_pc = if b_taken { 0x80148388 } else { 0x80148380 };
            }
            0x80148380 => {
                cyc += 2;
                p.r[7] = 0x0000007F;
                cur_pc = 0x80148394;
            }
            0x80148388 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[7] = p.r[3];
                cur_pc = if b_taken { 0x80148394 } else { 0x80148390 };
            }
            0x80148390 => {
                cyc += 1;
                p.r[7] = 0x00000000;
                cur_pc = 0x80148394;
            }
            0x80148394 => {
                cyc += 1;
                p.r[2] = p.r[7] & 0x7FFF;
                cur_pc = 0x80148398;
            }
            0x80148398 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[3].wrapping_add(0x00000180), p.r[2] as u16);
                cur_pc = 0x801483A8;
            }
            0x801483A8 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x2;
                cur_pc = if b_taken { 0x801483C0 } else { 0x801483B0 };
            }
            0x801483B0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0x8;
                if b_taken { p.cycles = cyc; p.pc = 0x80148474; return; }
                cur_pc = 0x801483B8;
            }
            0x801483B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80148428; return; }
                cur_pc = 0x801483C0;
            }
            0x801483C0 => {
                cyc += 5;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80148428; return; }
                cur_pc = 0x801483D4;
            }
            0x801483D4 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D0E00;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801483F0 => {
                cyc += 2;
                p.r[5] = 0x00008000;
                p.cycles = cyc; p.pc = 0x80148430; return;
            }
            0x801483F8 => {
                cyc += 2;
                p.r[5] = 0x00009000;
                p.cycles = cyc; p.pc = 0x80148430; return;
            }
            0x80148400 => {
                cyc += 2;
                p.r[5] = 0x0000A000;
                p.cycles = cyc; p.pc = 0x80148430; return;
            }
            0x80148408 => {
                cyc += 2;
                p.r[5] = 0x0000B000;
                p.cycles = cyc; p.pc = 0x80148430; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148410(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148410 => {
                cyc += 2;
                p.r[5] = 0x0000C000;
                cur_pc = 0x80148430;
            }
            0x80148418 => {
                cyc += 2;
                p.r[5] = 0x0000D000;
                cur_pc = 0x80148430;
            }
            0x80148420 => {
                cyc += 2;
                p.r[5] = 0x0000E000;
                cur_pc = 0x80148430;
            }
            0x80148428 => {
                cyc += 2;
                p.r[10] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0x00000000;
                cur_pc = 0x80148430;
            }
            0x80148430 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[10] & 0x7FFF;
                cur_pc = if b_taken { 0x80148464 } else { 0x80148438 };
            }
            0x80148438 => {
                cyc += 5;
                p.r[6] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6];
                cur_pc = if b_taken { 0x80148454 } else { 0x8014844C };
            }
            0x8014844C => {
                cyc += 2;
                p.r[10] = 0x0000007F;
                cur_pc = 0x80148460;
            }
            0x80148454 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[10] = p.r[3];
                cur_pc = if b_taken { 0x80148460 } else { 0x8014845C };
            }
            0x8014845C => {
                cyc += 1;
                p.r[10] = 0x00000000;
                cur_pc = 0x80148460;
            }
            0x80148460 => {
                cyc += 1;
                p.r[2] = p.r[10] & 0x7FFF;
                cur_pc = 0x80148464;
            }
            0x80148464 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[3].wrapping_add(0x00000182), p.r[2] as u16);
                cur_pc = 0x80148474;
            }
            0x80148474 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x40;
                cur_pc = if b_taken { 0x80148484 } else { 0x8014847C };
            }
            0x8014847C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148498 } else { 0x80148484 };
            }
            0x80148484 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B0), p.r[2] as u16);
                cur_pc = 0x80148498;
            }
            0x80148498 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x80;
                cur_pc = if b_taken { 0x801484A8 } else { 0x801484A0 };
            }
            0x801484A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801484BC } else { 0x801484A8 };
            }
            0x801484A8 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B2), p.r[2] as u16);
                cur_pc = 0x801484BC;
            }
            0x801484BC => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x100;
                cur_pc = if b_taken { 0x801484CC } else { 0x801484C4 };
            }
            0x801484C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148510 } else { 0x801484CC };
            }
            0x801484CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801484F4 } else { 0x801484DC };
            }
            0x801484DC => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFB;
                cur_pc = 0x8014850C;
            }
            0x801484F4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x4;
                cur_pc = 0x8014850C;
            }
            0x8014850C => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                cur_pc = 0x80148510;
            }
            0x80148510 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x200;
                p.cycles = cyc; p.pc = if b_taken { 0x80148520 } else { 0x80148518 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148518(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148518 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148564 } else { 0x80148520 };
            }
            0x80148520 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148548 } else { 0x80148530 };
            }
            0x80148530 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFE;
                cur_pc = 0x80148560;
            }
            0x80148548 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x1;
                cur_pc = 0x80148560;
            }
            0x80148560 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                cur_pc = 0x80148564;
            }
            0x80148564 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x400;
                cur_pc = if b_taken { 0x80148574 } else { 0x8014856C };
            }
            0x8014856C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148588 } else { 0x80148574 };
            }
            0x80148574 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000001C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B4), p.r[2] as u16);
                cur_pc = 0x80148588;
            }
            0x80148588 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x800;
                cur_pc = if b_taken { 0x80148598 } else { 0x80148590 };
            }
            0x80148590 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801485AC } else { 0x80148598 };
            }
            0x80148598 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B6), p.r[2] as u16);
                cur_pc = 0x801485AC;
            }
            0x801485AC => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x1000;
                cur_pc = if b_taken { 0x801485BC } else { 0x801485B4 };
            }
            0x801485B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148600 } else { 0x801485BC };
            }
            0x801485BC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801485E4 } else { 0x801485CC };
            }
            0x801485CC => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFF7;
                cur_pc = 0x801485FC;
            }
            0x801485E4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x8;
                cur_pc = 0x801485FC;
            }
            0x801485FC => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                cur_pc = 0x80148600;
            }
            0x80148600 => {
                cyc += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x2000;
                cur_pc = if b_taken { 0x80148610 } else { 0x80148608 };
            }
            0x80148608 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148654 } else { 0x80148610 };
            }
            0x80148610 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148638 } else { 0x80148620 };
            }
            0x80148620 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFD;
                cur_pc = 0x80148650;
            }
            0x80148638 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x2;
                cur_pc = 0x80148650;
            }
            0x80148650 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                cur_pc = 0x80148654;
            }
            0x80148654 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148660(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148660 => {
                cyc += 1;
                p.r[2] = 0x00002544;
                cur_pc = 0x80148664;
            }
            0x80148664 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00007FE8), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFBDC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80148664 } else { 0x8014867C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014867C => {
                cyc += 4;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[28].wrapping_add(0x00000358), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014868C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x801486A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801490B0; return;
            }
            0x801486A8 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x80148724 } else { 0x801486B4 };
            }
            0x801486B4 => {
                cyc += 2;
                p.r[31] = 0x801486BC;
                p.cycles = cyc; p.pc = 0x801491A0; return;
            }
            0x801486BC => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80148724 } else { 0x801486C8 };
            }
            0x801486C8 => {
                cyc += 11;
                p.w32(p.r[16], p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = 0x00000100;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x801486F8 } else { 0x801486F4 };
            }
            0x801486F4 => {
                cyc += 1;
                p.r[2] = 0x00000020;
                cur_pc = 0x801486F8;
            }
            0x801486F8 => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148710;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x80148710 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148724;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x80148724 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148740 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8014875C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x801490B0; return;
            }
            0x8014875C => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014884C; return; }
                cur_pc = 0x80148768;
            }
            0x80148768 => {
                cyc += 2;
                p.r[31] = 0x80148770;
                p.cycles = cyc; p.pc = 0x801491A0; return;
            }
            0x80148770 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8014884C; return; }
                cur_pc = 0x8014877C;
            }
            0x8014877C => {
                cyc += 9;
                p.w32(p.r[16], p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x801487A0;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x801487A0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x801487B4;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x801487B4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014880C; return; }
                cur_pc = 0x801487D4;
            }
            0x801487D4 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x801487D8;
            }
            0x801487D8 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x801487F0 } else { 0x801487E8 };
            }
            0x801487E8 => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = 0x00000001;
                cur_pc = 0x801487F0;
            }
            0x801487F0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x8014880C; return; }
                cur_pc = 0x80148804;
            }
            0x80148804 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x8014880C; return; }
                cur_pc = 0x801487D8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014880c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014880C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x80148824 } else { 0x80148820 };
            }
            0x80148820 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80148820); return;
            }
            0x80148824 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8014883C } else { 0x80148830 };
            }
            0x80148830 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8014883C } else { 0x80148838 };
            }
            0x80148838 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80148838); return;
            }
            0x8014883C => {
                cyc += 4;
                p.r[2] = p.lo;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x8014884C;
            }
            0x8014884C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148868 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80148878;
                p.cycles = cyc; p.pc = 0x80149120; return;
            }
            0x80148878 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8014888C } else { 0x80148884 };
            }
            0x80148884 => {
                cyc += 2;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                cur_pc = 0x8014888C;
            }
            0x8014888C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014889C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x801488B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801490B0; return;
            }
            0x801488B8 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80148998; return; }
                cur_pc = 0x801488C4;
            }
            0x801488C4 => {
                cyc += 2;
                p.r[31] = 0x801488CC;
                p.cycles = cyc; p.pc = 0x801491A0; return;
            }
            0x801488CC => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80148998; return; }
                cur_pc = 0x801488D8;
            }
            0x801488D8 => {
                cyc += 12;
                p.w32(p.r[16], p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148908;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x80148908 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x8014891C;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.cycles = cyc; p.pc = 0x8014DD30; return;
            }
            0x8014891C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = 0x00000000;
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80148940 } else { 0x80148930 };
            }
            0x80148930 => {
                cyc += 4;
                p.r[2] = 0x00000007;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80148998; return;
            }
            0x80148940 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x80148998; return; }
                cur_pc = 0x80148964;
            }
            0x80148964 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8014897C } else { 0x80148974 };
            }
            0x80148974 => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = 0x00000001;
                cur_pc = 0x8014897C;
            }
            0x8014897C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x80148998; return; }
                cur_pc = 0x80148990;
            }
            0x80148990 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x80148998; return; }
                cur_pc = 0x80148964;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148998(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148998 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801489B4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r8(p.r[4]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[5];
                cur_pc = if b_taken { 0x801489E0 } else { 0x801489D8 };
            }
            0x801489D8 => {
                cyc += 2;
                p.r[17] = p.r[4];
                cur_pc = 0x801489FC;
            }
            0x801489E0 => {
                cyc += 5;
                p.r[5] = p.r8(p.r[4]) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0E20;
                p.r[31] = 0x801489F4;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x801489F4 => {
                cyc += 2;
                cur_pc = 0x80148B00;
            }
            0x801489FC => {
                cyc += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x80148A0C;
                p.cycles = cyc; p.pc = 0x80149018; return;
            }
            0x80148A0C => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x80148B00 } else { 0x80148A18 };
            }
            0x80148A18 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000000F)) as u32;
                                p.r[3] = p.r[3] >> 2;
                p.r[3] = p.r[3] & 0x1C;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000012);
                p.r[4] = p.r16(p.r[2]) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[2]) as u32;
                p.r[2] = p.r[4] & 0x3F;
                p.r[2] = p.r[2] << 4;
                p.r[4] = p.r[4] >> 6;
                p.r[3] = p.r[3] >> 7;
                p.r[3] = p.r[3] & 0x3;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x80148A7C } else { 0x80148A78 };
            }
            0x80148A78 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x80148A7C;
            }
            0x80148A7C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000100;
                cur_pc = if b_taken { 0x80148A90 } else { 0x80148A8C };
            }
            0x80148A8C => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x80148A90;
            }
            0x80148A90 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148ACC } else { 0x80148ABC };
            }
            0x80148ABC => {
                cyc += 4;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[31] = 0x80148ACC;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8014889C; return;
            }
            0x80148ACC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148AEC } else { 0x80148ADC };
            }
            0x80148ADC => {
                cyc += 4;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[31] = 0x80148AEC;
                p.r[6] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8014889C; return;
            }
            0x80148AEC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148B00 } else { 0x80148AFC };
            }
            0x80148AFC => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000002), 0u32 as u16);
                cur_pc = 0x80148B00;
            }
            0x80148B00 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148B1C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = 0x80148B34;
            }
            0x80148B34 => {
                cyc += 7;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80197FE8;
                p.r[4] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80148BC0; return; }
                cur_pc = 0x80148B50;
            }
            0x80148B50 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148B78 } else { 0x80148B68 };
            }
            0x80148B68 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80148B88; return; }
                cur_pc = 0x80148B78;
            }
            0x80148B78 => {
                cyc += 2;
                p.r[31] = 0x80148B80;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.cycles = cyc; p.pc = 0x80148ED8; return;
            }
            0x80148B80 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80148BC8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148b88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148B88 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148BA8 } else { 0x80148B98 };
            }
            0x80148B98 => {
                cyc += 2;
                p.r[31] = 0x80148BA0;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.cycles = cyc; p.pc = 0x80148BEC; return;
            }
            0x80148BA0 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80148BC8;
            }
            0x80148BA8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148BC0 } else { 0x80148BB8 };
            }
            0x80148BB8 => {
                cyc += 2;
                p.r[31] = 0x80148BC0;
                p.cycles = cyc; p.pc = 0x80148D7C; return;
            }
            0x80148BC0 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80148BC8;
            }
            0x80148BC8 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80148B34; return; }
                cur_pc = 0x80148BD4;
            }
            0x80148BD4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148BEC => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148D68 } else { 0x80148C28 };
            }
            0x80148C28 => {
                cyc += 12;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148C7C } else { 0x80148C58 };
            }
            0x80148C58 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148C7C } else { 0x80148C70 };
            }
            0x80148C70 => {
                cyc += 3;
                p.w32(p.r[16], 0u32);
                cur_pc = 0x80148D3C;
            }
            0x80148C7C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00008000;
                cur_pc = if b_taken { 0x80148CB0 } else { 0x80148C94 };
            }
            0x80148C94 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x00000024), p.r[3] as u16);
                cur_pc = 0x80148D3C;
            }
            0x80148CB0 => {
                cyc += 8;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80148D00 } else { 0x80148CD0 };
            }
            0x80148CD0 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[2] = 0x00008000;
                p.w16(p.r[3].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 1;
                cur_pc = 0x80148D34;
            }
            0x80148D00 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148D3C } else { 0x80148D18 };
            }
            0x80148D18 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 1;
                cur_pc = 0x80148D34;
            }
            0x80148D34 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x00000024), 0u32 as u16);
                cur_pc = 0x80148D3C;
            }
            0x80148D3C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80148D58;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x8014DCEC; return;
            }
            0x80148D58 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x80148D68;
            }
            0x80148D68 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148D7C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80148E24; return; }
                cur_pc = 0x80148D94;
            }
            0x80148D94 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80148E08 } else { 0x80148DA4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148da4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148DA4 => {
                cyc += 1;
                p.r[6] = 0x00000001;
                cur_pc = 0x80148DA8;
            }
            0x80148DA8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148DF0 } else { 0x80148DC0 };
            }
            0x80148DC0 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[2].wrapping_add(0x00000024), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                cur_pc = 0x80148DF4;
            }
            0x80148DF0 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[6]);
                cur_pc = 0x80148DF4;
            }
            0x80148DF4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148DA8 } else { 0x80148E08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148E08 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148EAC } else { 0x80148E18 };
            }
            0x80148E18 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), 0u32);
                cur_pc = 0x80148EAC;
            }
            0x80148E24 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80148EC8 } else { 0x80148E34 };
            }
            0x80148E34 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80148EAC } else { 0x80148E44 };
            }
            0x80148E44 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148E94 } else { 0x80148E5C };
            }
            0x80148E5C => {
                cyc += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000224)) as u32;
                                p.w16(p.r[2].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                cur_pc = 0x80148E98;
            }
            0x80148E94 => {
                cyc += 1;
                p.w32(p.r[4], 0u32);
                cur_pc = 0x80148E98;
            }
            0x80148E98 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80148E44 } else { 0x80148EAC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148EAC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80148EC8;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x8014DCEC; return;
            }
            0x80148EC8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80148ED8 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80149004; return; }
                cur_pc = 0x80148F14;
            }
            0x80148F14 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80148F88 } else { 0x80148F24 };
            }
            0x80148F24 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80148F5C } else { 0x80148F34 };
            }
            0x80148F34 => {
                cyc += 1;
                p.r[3] = p.r[16];
                cur_pc = 0x80148F38;
            }
            0x80148F38 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000226), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80148F38 } else { 0x80148F58 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148F58 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                cur_pc = 0x80148F5C;
            }
            0x80148F5C => {
                cyc += 11;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000224), p.r[3] as u16);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.cycles = cyc; p.pc = 0x80148FE8; return;
            }
            0x80148F88 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80148FC0; return; }
                cur_pc = 0x80148F98;
            }
            0x80148F98 => {
                cyc += 1;
                p.r[3] = p.r[16];
                p.cycles = cyc; p.pc = 0x80148F9C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148f9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80148F9C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000224)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80148F9C } else { 0x80148FBC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80148FBC => {
                cyc += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                cur_pc = 0x80148FC0;
            }
            0x80148FC0 => {
                cyc += 10;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000224)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                cur_pc = 0x80148FE8;
            }
            0x80148FE8 => {
                cyc += 2;
                p.r[31] = 0x80148FF0;
                p.cycles = cyc; p.pc = 0x8014DCEC; return;
            }
            0x80148FF0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x80149004;
            }
            0x80149004 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149018 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x80149074 } else { 0x80149028 };
            }
            0x80149028 => {
                cyc += 2;
                p.r[7] = p.r[2];
                p.r[3] = 0x00000000;
                cur_pc = 0x80149030;
            }
            0x80149030 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E58)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80149060 } else { 0x80149048 };
            }
            0x80149048 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E5A)) as u32;
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801490A8 } else { 0x80149060 };
            }
            0x80149060 => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x80149030 } else { 0x80149070 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80149070 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                cur_pc = 0x80149074;
            }
            0x80149074 => {
                cyc += 6;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 20 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x00000358), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80149094 } else { 0x8014908C };
            }
            0x8014908C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x801490A8;
            }
            0x80149094 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80197E58;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801490A8;
            }
            0x801490A8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801490B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x80149114 } else { 0x801490C0 };
            }
            0x801490C0 => {
                cyc += 4;
                p.r[8] = p.r[2];
                p.r[6] = 0x80190000;
                p.r[6] = 0x80197E58;
                p.r[3] = 0x00000000;
                cur_pc = 0x801490D0;
            }
            0x801490D0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E58)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80149100 } else { 0x801490E8 };
            }
            0x801490E8 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E5A)) as u32;
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[6];
                cur_pc = if b_taken { 0x80149118 } else { 0x80149100 };
            }
            0x80149100 => {
                cyc += 5;
                p.r[6] = p.r[6].wrapping_add(0x00000014);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x801490D0 } else { 0x80149114 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80149114 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80149118;
            }
            0x80149118 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149120 => {
                cyc += 4;
                p.r[7] = 0x00000000;
                p.r[8] = 0x80190000;
                p.r[8] = 0x80197FE8;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149130; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149130(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80149130 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007FE8));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80149180 } else { 0x80149148 };
            }
            0x80149148 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8008));
                                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80149180 } else { 0x8014916C };
            }
            0x8014916C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[8];
                cur_pc = if b_taken { 0x80149198 } else { 0x80149180 };
            }
            0x80149180 => {
                cyc += 5;
                p.r[8] = p.r[8].wrapping_add(0x00000424);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000424);
                cur_pc = if b_taken { 0x80149130 } else { 0x80149194 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80149194 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80149198;
            }
            0x80149198 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801491A0 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x80190000;
                p.r[5] = 0x80197FE8;
                p.r[3] = 0x00000000;
                cur_pc = 0x801491B0;
            }
            0x801491B0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007FE8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x801491E0 } else { 0x801491C8 };
            }
            0x801491C8 => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000424);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000424);
                cur_pc = if b_taken { 0x801491B0 } else { 0x801491DC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801491DC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x801491E0;
            }
            0x801491E0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801491E8 => {
                cyc += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[20] = p.r[5];
                p.r[19] = p.r[6];
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[18] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[18];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x80149268;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80149344; return;
            }
            0x80149268 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000124), p.r[2]);
                let b_taken = p.r[19] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80149278 } else { 0x80149274 };
            }
            0x80149274 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000124), p.r[2]);
                cur_pc = 0x80149278;
            }
            0x80149278 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000124));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[16].wrapping_add(0x00000080);
                if b_taken { p.cycles = cyc; p.pc = 0x80149320; return; }
                cur_pc = 0x80149288;
            }
            0x80149288 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[18];
                p.r[31] = 0x80149298;
                p.r[6] = p.r[16].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80149298 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x801492A4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80140984; return;
            }
            0x801492A4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x801492B0;
                p.r[4] = p.r[4].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x801492B0 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801492BC;
                p.r[5] = p.r[16].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            0x801492BC => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801492F4; return; }
                cur_pc = 0x801492C4;
            }
            0x801492C4 => {
                cyc += 2;
                p.r[31] = 0x801492CC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x801492CC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000040);
                p.r[31] = 0x801492DC;
                p.r[4] = p.r[4].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            0x801492DC => {
                cyc += 2;
                p.r[31] = 0x801492E4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x801492E4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000060);
                p.r[31] = 0x801492F4;
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801492f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801492F4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80149300;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80140984; return;
            }
            0x80149300 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[31] = 0x80149314;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x80149314 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80149320;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            0x80149320 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149344 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[18] = p.r[5];
                cur_pc = if b_taken { 0x80149418 } else { 0x80149378 };
            }
            0x80149378 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000015)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014941C } else { 0x8014938C };
            }
            0x8014938C => {
                cyc += 5;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801493A0;
                p.r[4] = p.r[4].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801493A0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014941C } else { 0x801493B4 };
            }
            0x801493B4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014941C } else { 0x801493C8 };
            }
            0x801493C8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014941C } else { 0x801493DC };
            }
            0x801493DC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[5] = p.r[18];
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801493F0;
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801493F0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014941C } else { 0x80149404 };
            }
            0x80149404 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014941C } else { 0x80149418 };
            }
            0x80149418 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8014941C;
            }
            0x8014941C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149438 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000035C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149444 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000035C));
                p.w32(p.r[28].wrapping_add(0x0000035C), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x00000120), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149458 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r[16].wrapping_add(0x00000080);
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017E89C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8014947C;
                p.r[6] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8014947C => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017E89C;
                p.r[31] = 0x80149490;
                p.r[6] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80149490 => {
                cyc += 33;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006FC));
                p.r[4] = 0x00000000;
                p.w16(p.r[16].wrapping_add(0x000000A0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000A2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000A4), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x000000A8), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000AC), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000B0), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000094), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000009C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000054), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000058), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000005C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000074), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000078), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000007C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x0000011C), 0u32);
                p.w32(p.r[16], 0u32);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000118), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000120), 0u32);
                p.r[31] = 0x80149514;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x80149514 => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014952C => {
                cyc += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000708));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014955C; return; }
                cur_pc = 0x80149544;
            }
            0x80149544 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0E4C;
                p.r[31] = 0x80149554;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80149554 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149594; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014955c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014955C => {
                cyc += 10;
                p.r[16] = p.r[5] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 3;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x8019A950;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80149584;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80149458; return;
            }
            0x80149584 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000708));
                p.r[2] = p.r[16];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000708), p.r[3]);
                cur_pc = 0x80149594;
            }
            0x80149594 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801495A8 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000011C), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801495B4 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000704), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801495C0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000708), 0u32);
                p.r[31] = 0x801495D4;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801495D4 => {
                cyc += 9;
                p.r[3] = 0x00000008;
                p.w32(p.r[28].wrapping_add(0x000006FC), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000118), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x0000035C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000700), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801495F8 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006FC));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149604 => {
                cyc += 4;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149614 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000700));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8014963C } else { 0x8014962C };
            }
            0x8014962C => {
                cyc += 2;
                p.r[31] = 0x80149634;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80149634 => {
                cyc += 2;
                p.w32(p.r[28].wrapping_add(0x00000700), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[16]);
                cur_pc = 0x8014963C;
            }
            0x8014963C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149650 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000700));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014965C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x8014967C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x8014967C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80149688;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x80149688 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80149694;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x80149694 => {
                cyc += 5;
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[5] = p.r[17];
                p.r[31] = 0x801496A8;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x8015424C; return;
            }
            0x801496A8 => {
                cyc += 2;
                p.r[31] = 0x801496B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x801496B0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[31] = 0x801496BC;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80140440; return;
            }
            0x801496BC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[31] = 0x801496C8;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.cycles = cyc; p.pc = 0x80140470; return;
            }
            0x801496C8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[4] = p.r32(p.r[2]);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[31] = 0x801496E4;
                p.cycles = cyc; p.pc = 0x8014A1A8; return;
            }
            0x801496E4 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149704 => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5]) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.cycles = cyc; p.pc = 0x801497C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801497c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801497C4 => {
                cyc += 40;
                p.w32(p.r[6], p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.r[13] = p.r16(p.r[5].wrapping_add(0x00000014)) as u32;
                p.r[14] = p.r32(p.r[5].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000001C));
                p.r[14] = p.r[14] << 16;
                p.r[13] = p.r[13] | p.r[14];
                p.gte.write_data(0, p.r[13]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[9]);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[8] = p.r[8].wrapping_add(p.r[11]);
                p.r[9] = p.r[9].wrapping_add(p.r[12]);
                p.r[10] = p.r[10].wrapping_add(p.r[13]);
                p.w32(p.r[6].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[6].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[6].wrapping_add(0x0000001C), p.r[10]);
                p.r[2] = p.r[6];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149864 => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5]) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                cur_pc = 0x80149924;
            }
            0x80149924 => {
                cyc += 19;
                p.w32(p.r[6], p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[6];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149970 => {
                cyc += 48;
                p.r[8] = p.r16(p.r[4]) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.w32(p.r[5], p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                cur_pc = 0x80149A30;
            }
            0x80149A30 => {
                cyc += 9;
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[5];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149a54(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80149A54 => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.w32(p.r[4], p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                cur_pc = 0x80149B14;
            }
            0x80149B14 => {
                cyc += 10;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[4].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[4];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149B3C => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5]) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                cur_pc = 0x80149BFC;
            }
            0x80149BFC => {
                cyc += 20;
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[10] = p.gte.read_data(11);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.gte.write_ctrl(0, p.r[14]);
                p.gte.write_ctrl(1, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(3, p.r[24]);
                p.gte.write_ctrl(4, p.r[10]);
                p.r[2] = p.r[4];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149C4C => {
                cyc += 15;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r32(p.r[5]);
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000008));
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x80149CA4 } else { 0x80149C88 };
            }
            0x80149C88 => {
                cyc += 6;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                p.r[8] = p.r[8] & 0x7FFF;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                let b_taken = 0u32 == 0u32;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                cur_pc = if b_taken { 0x80149CA8 } else { 0x80149CA0 };
            }
            0x80149CA0 => {
                cyc += 1;
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                cur_pc = 0x80149CA4;
            }
            0x80149CA4 => {
                cyc += 1;
                p.r[8] = p.r[8] & 0x7FFF;
                cur_pc = 0x80149CA8;
            }
            0x80149CA8 => {
                cyc += 2;
                let b_taken = (p.r[9] as i32) >= 0;
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x80149CCC } else { 0x80149CB0 };
            }
            0x80149CB0 => {
                cyc += 6;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                p.r[9] = p.r[9] & 0x7FFF;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                cur_pc = if b_taken { 0x80149CD0 } else { 0x80149CC8 };
            }
            0x80149CC8 => {
                cyc += 1;
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                cur_pc = 0x80149CCC;
            }
            0x80149CCC => {
                cyc += 1;
                p.r[9] = p.r[9] & 0x7FFF;
                cur_pc = 0x80149CD0;
            }
            0x80149CD0 => {
                cyc += 2;
                let b_taken = (p.r[10] as i32) >= 0;
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x80149CF4 } else { 0x80149CD8 };
            }
            0x80149CD8 => {
                cyc += 6;
                p.r[10] = 0u32.wrapping_sub(p.r[10]);
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                p.r[10] = p.r[10] & 0x7FFF;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                let b_taken = 0u32 == 0u32;
                p.r[10] = 0u32.wrapping_sub(p.r[10]);
                cur_pc = if b_taken { 0x80149CF8 } else { 0x80149CF0 };
            }
            0x80149CF0 => {
                cyc += 1;
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                cur_pc = 0x80149CF4;
            }
            0x80149CF4 => {
                cyc += 1;
                p.r[10] = p.r[10] & 0x7FFF;
                cur_pc = 0x80149CF8;
            }
            0x80149CF8 => {
                cyc += 15;
                p.gte.write_data(9, p.r[11]);
                p.gte.write_data(10, p.r[12]);
                p.gte.write_data(11, p.r[13]);
                                p.gte.execute(0x4A41E012);
                p.r[11] = p.gte.read_data(25);
                p.r[12] = p.gte.read_data(26);
                p.r[13] = p.gte.read_data(27);
                p.gte.write_data(9, p.r[8]);
                p.gte.write_data(10, p.r[9]);
                p.gte.write_data(11, p.r[10]);
                                p.gte.execute(0x4A49E012);
                let b_taken = (p.r[11] as i32) >= 0;
                cur_pc = if b_taken { 0x80149D44 } else { 0x80149D34 };
            }
            0x80149D34 => {
                cyc += 4;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                p.r[11] = p.r[11] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                cur_pc = if b_taken { 0x80149D48 } else { 0x80149D44 };
            }
            0x80149D44 => {
                cyc += 1;
                p.r[11] = p.r[11] << 3;
                cur_pc = 0x80149D48;
            }
            0x80149D48 => {
                cyc += 2;
                let b_taken = (p.r[12] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80149D60 } else { 0x80149D50 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149d50(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80149D50 => {
                cyc += 4;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                p.r[12] = p.r[12] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                cur_pc = if b_taken { 0x80149D64 } else { 0x80149D60 };
            }
            0x80149D60 => {
                cyc += 1;
                p.r[12] = p.r[12] << 3;
                cur_pc = 0x80149D64;
            }
            0x80149D64 => {
                cyc += 2;
                let b_taken = (p.r[13] as i32) >= 0;
                cur_pc = if b_taken { 0x80149D7C } else { 0x80149D6C };
            }
            0x80149D6C => {
                cyc += 4;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                p.r[13] = p.r[13] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                cur_pc = if b_taken { 0x80149D80 } else { 0x80149D7C };
            }
            0x80149D7C => {
                cyc += 1;
                p.r[13] = p.r[13] << 3;
                cur_pc = 0x80149D80;
            }
            0x80149D80 => {
                cyc += 11;
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[8] = p.r[8].wrapping_add(p.r[11]);
                p.r[9] = p.r[9].wrapping_add(p.r[12]);
                p.r[10] = p.r[10].wrapping_add(p.r[13]);
                p.w32(p.r[6], p.r[8]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[10]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[6];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149DAC => {
                cyc += 12;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[9]);
                                p.gte.execute(0x4A486012);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.r[6];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149DDC => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[11] = p.r32(p.r[5]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[12] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[13] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r[4];
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[11]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4], p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[12]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                cur_pc = 0x80149E9C;
            }
            0x80149E9C => {
                cyc += 25;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[13]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149F00 => {
                cyc += 6;
                p.r[14] = 0x80180000;
                p.r[14] = p.ram[0x5FA32];
                                p.r[1] = if (p.r[14] as i32) < 640 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = 0x80180000;
                cur_pc = if b_taken { 0x80149F3C } else { 0x80149F18 };
            }
            0x80149F18 => {
                cyc += 4;
                p.w32(p.r[1].wrapping_add(0xFFFFE8BC), p.r[31]);
                p.r[4] = 0x80180000;
                p.r[31] = 0x80149F28;
                p.r[4] = 0x8017EB4C;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80149F28 => {
                cyc += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.ram[0x5FA2F];
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149F3C => {
                cyc += 25;
                p.r[15] = 0x80180000;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15].wrapping_add(0xFFFFE8CC);
                p.r[8] = p.gte.read_ctrl(0);
                p.r[9] = p.gte.read_ctrl(1);
                p.w32(p.r[15], p.r[8]);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[9]);
                p.r[8] = p.gte.read_ctrl(2);
                p.r[9] = p.gte.read_ctrl(3);
                p.w32(p.r[15].wrapping_add(0x00000008), p.r[8]);
                p.w32(p.r[15].wrapping_add(0x0000000C), p.r[9]);
                p.r[8] = p.gte.read_ctrl(4);
                                p.w32(p.r[15].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.gte.read_ctrl(5);
                p.r[9] = p.gte.read_ctrl(6);
                p.r[10] = p.gte.read_ctrl(7);
                p.w32(p.r[15].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[15].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[15].wrapping_add(0x0000001C), p.r[10]);
                p.r[14] = p.r[14].wrapping_add(0x00000020);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FA32, p.r[14]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149FA0 => {
                cyc += 5;
                p.r[14] = 0x80180000;
                p.r[14] = p.ram[0x5FA32];
                                let b_taken = (p.r[14] as i32) > 0;
                p.r[1] = 0x80180000;
                cur_pc = if b_taken { 0x80149FD8 } else { 0x80149FB4 };
            }
            0x80149FB4 => {
                cyc += 4;
                p.w32(p.r[1].wrapping_add(0xFFFFE8BC), p.r[31]);
                p.r[4] = 0x80180000;
                p.r[31] = 0x80149FC4;
                p.r[4] = 0x8017EB7D;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80149FC4 => {
                cyc += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.ram[0x5FA2F];
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80149FD8 => {
                cyc += 26;
                p.r[14] = p.r[14].wrapping_add(0xFFFFFFE0);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FA32, p.r[14]);
                p.r[15] = 0x80180000;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15].wrapping_add(0xFFFFE8CC);
                p.r[8] = p.r32(p.r[15]);
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000004));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000008));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x0000000C));
                p.gte.write_ctrl(2, p.r[8]);
                p.gte.write_ctrl(3, p.r[9]);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000010));
                                p.gte.write_ctrl(4, p.r[8]);
                                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[15].wrapping_add(0x0000001C));
                p.gte.write_ctrl(5, p.r[8]);
                p.gte.write_ctrl(6, p.r[9]);
                p.gte.write_ctrl(7, p.r[10]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

