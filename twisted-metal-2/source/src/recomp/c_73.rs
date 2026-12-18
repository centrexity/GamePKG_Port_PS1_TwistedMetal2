// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015EDD4 {
        if v_pc >= 0x8015E008 && v_pc <= 0x8015E1E0 { f_8015e008(p); return; }
        if v_pc >= 0x8015E1E4 && v_pc <= 0x8015E3C8 { f_8015e1e4(p); return; }
        if v_pc >= 0x8015E400 && v_pc <= 0x8015E57C { f_8015e400(p); return; }
        if v_pc >= 0x8015E59C && v_pc <= 0x8015E710 { f_8015e59c(p); return; }
        if v_pc >= 0x8015E720 && v_pc <= 0x8015E898 { f_8015e720(p); return; }
        if v_pc >= 0x8015E8B0 && v_pc <= 0x8015EA94 { f_8015e8b0(p); return; }
        if v_pc >= 0x8015EAA4 && v_pc <= 0x8015EC58 { f_8015eaa4(p); return; }
        if v_pc >= 0x8015EC78 && v_pc <= 0x8015EDC8 { f_8015ec78(p); return; }
    } else {
        if v_pc < 0x8015F670 {
            if v_pc >= 0x8015EDD4 && v_pc <= 0x8015EFF8 { f_8015edd4(p); return; }
            if v_pc >= 0x8015EFFC && v_pc <= 0x8015F1E8 { f_8015effc(p); return; }
            if v_pc >= 0x8015F20C && v_pc <= 0x8015F4B8 { f_8015f20c(p); return; }
            if v_pc >= 0x8015F4DC && v_pc <= 0x8015F668 { f_8015f4dc(p); return; }
        } else {
            if v_pc >= 0x8015F670 && v_pc <= 0x8015F838 { f_8015f670(p); return; }
            if v_pc >= 0x8015F83C && v_pc <= 0x8015FAE0 { f_8015f83c(p); return; }
            if v_pc >= 0x8015FB10 && v_pc <= 0x8015FCA8 { f_8015fb10(p); return; }
            if v_pc >= 0x8015FCB4 && v_pc <= 0x8015FE00 { f_8015fcb4(p); return; }
            if v_pc >= 0x8015FE10 && v_pc <= 0x8015FFB0 { f_8015fe10(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8015e008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E008 => {
                cyc += 1;
                p.r[3] = p.r[8];
                cur_pc = 0x8015E00C;
            }
            0x8015E00C => {
                cyc += 4;
                p.w32(p.r[19], p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7];
                cur_pc = if b_taken { 0x8015E020 } else { 0x8015E01C };
            }
            0x8015E01C => {
                cyc += 1;
                p.r[6] = p.r[3];
                cur_pc = 0x8015E020;
            }
            0x8015E020 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[20]);
                                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[19], p.r[6]);
                cur_pc = if b_taken { 0x8015E038 } else { 0x8015E034 };
            }
            0x8015E034 => {
                cyc += 1;
                p.r[5] = p.r[8];
                cur_pc = 0x8015E038;
            }
            0x8015E038 => {
                cyc += 4;
                p.r[3] = p.r[7];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[20], p.r[5]);
                cur_pc = if b_taken { 0x8015E04C } else { 0x8015E048 };
            }
            0x8015E048 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x8015E04C;
            }
            0x8015E04C => {
                cyc += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[20], p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004AC), p.r[4]);
                p.r[31] = 0x8015E08C;
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8015E08C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004B0));
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x000004AC), p.r[4]);
                p.r[3] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8015E0B0 } else { 0x8015E0A4 };
            }
            0x8015E0A4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000049C));
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[2]);
                cur_pc = 0x8015E0B0;
            }
            0x8015E0B0 => {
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
            0x8015E0D4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E0E8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015E144; return;
            }
            0x8015E0E8 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E100 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015E11C;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x8015E144; return;
            }
            0x8015E11C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8015E128;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x8015E128 => {
                cyc += 7;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E144 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E15C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x8015E15C => {
                cyc += 8;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E17C => {
                cyc += 5;
                p.w32(p.r[4].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E190 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E19C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[18] = p.r[17];
                cur_pc = 0x8015E1BC;
            }
            0x8015E1BC => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015E204; return; }
                cur_pc = 0x8015E1C4;
            }
            0x8015E1C4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015E1E4; return; }
                cur_pc = 0x8015E1E0;
            }
            0x8015E1E0 => {
                cyc += 1;
                p.r[18] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015E1E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e1e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E1E4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015E234 } else { 0x8015E1F8 };
            }
            0x8015E1F8 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.cycles = cyc; p.pc = 0x8015E1BC; return;
            }
            0x8015E204 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[18];
                cur_pc = if b_taken { 0x8015E284 } else { 0x8015E20C };
            }
            0x8015E20C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E22C;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E22C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015E388;
            }
            0x8015E234 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E27C;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E27C => {
                cyc += 2;
                p.r[2] = p.r[16];
                cur_pc = 0x8015E388;
            }
            0x8015E284 => {
                cyc += 17;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w32(p.r[18].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0x00000005;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8015E308 } else { 0x8015E2C8 };
            }
            0x8015E2C8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0x00000006;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015E308 } else { 0x8015E2D8 };
            }
            0x8015E2D8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015E308 } else { 0x8015E2E8 };
            }
            0x8015E2E8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015E308 } else { 0x8015E2F8 };
            }
            0x8015E2F8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0x00000009;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015E31C } else { 0x8015E308 };
            }
            0x8015E308 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015E31C } else { 0x8015E318 };
            }
            0x8015E318 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8015E31C;
            }
            0x8015E31C => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015E364 } else { 0x8015E324 };
            }
            0x8015E324 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E344;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E344 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E364;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E364 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E384;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E384 => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x8015E388;
            }
            0x8015E388 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E3A4 => {
                cyc += 2;
                let b_taken = p.r[6] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015E420; return; }
                cur_pc = 0x8015E3AC;
            }
            0x8015E3AC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015E3C8 } else { 0x8015E3BC };
            }
            0x8015E3BC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                cur_pc = 0x8015E3C8;
            }
            0x8015E3C8 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[6]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015E404 } else { 0x8015E400 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e400(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E400 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[5]);
                cur_pc = 0x8015E404;
            }
            0x8015E404 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015E47C } else { 0x8015E414 };
            }
            0x8015E414 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                cur_pc = 0x8015E47C;
            }
            0x8015E420 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015E448 } else { 0x8015E430 };
            }
            0x8015E430 => {
                cyc += 6;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x8015E468;
            }
            0x8015E448 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                cur_pc = 0x8015E468;
            }
            0x8015E468 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                cur_pc = 0x8015E47C;
            }
            0x8015E47C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E484 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x8015E4D4 } else { 0x8015E49C };
            }
            0x8015E49C => {
                cyc += 1;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x0000000C));
                cur_pc = 0x8015E4A0;
            }
            0x8015E4A0 => {
                cyc += 3;
                                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8015E4D0 } else { 0x8015E4AC };
            }
            0x8015E4AC => {
                cyc += 6;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015E4D4 } else { 0x8015E4C4 };
            }
            0x8015E4C4 => {
                cyc += 3;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000004));
                cur_pc = 0x8015E4A0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E4D0 => {
                cyc += 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x8015E4D4;
            }
            0x8015E4D4 => {
                cyc += 2;
                p.r[31] = 0x8015E4DC;
                p.cycles = cyc; p.pc = 0x8015E3A4; return;
            }
            0x8015E4DC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E4EC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[17] = p.r[5];
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015E548 } else { 0x8015E520 };
            }
            0x8015E520 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E540;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E540 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015E564;
            }
            0x8015E548 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8015E554;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015E6B4; return;
            }
            0x8015E554 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8015E560;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E484; return;
            }
            0x8015E560 => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x8015E564;
            }
            0x8015E564 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E57C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[16] = p.r[5];
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[6];
                p.cycles = cyc; p.pc = if b_taken { 0x8015E62C } else { 0x8015E59C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e59c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E59C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015E5D0 } else { 0x8015E5B4 };
            }
            0x8015E5B4 => {
                cyc += 2;
                p.r[31] = 0x8015E5BC;
                p.cycles = cyc; p.pc = 0x8015E484; return;
            }
            0x8015E5BC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8015E5C8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160174; return;
            }
            0x8015E5C8 => {
                cyc += 2;
                cur_pc = 0x8015E64C;
            }
            0x8015E5D0 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[3] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x8015E64C } else { 0x8015E5E4 };
            }
            0x8015E5E4 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000115C));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E5FC => {
                cyc += 2;
                p.r[31] = 0x8015E604;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015E19C; return;
            }
            0x8015E604 => {
                cyc += 2;
                cur_pc = 0x8015E614;
            }
            0x8015E60C => {
                cyc += 2;
                p.r[31] = 0x8015E614;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015E4EC; return;
            }
            0x8015E614 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8015E64C } else { 0x8015E61C };
            }
            0x8015E61C => {
                cyc += 2;
                p.r[31] = 0x8015E624;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80160174; return;
            }
            0x8015E624 => {
                cyc += 2;
                cur_pc = 0x8015E64C;
            }
            0x8015E62C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E64C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E64C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E664 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000000C));
                cur_pc = 0x8015E67C;
            }
            0x8015E67C => {
                cyc += 3;
                                let b_taken = p.r[16] == 0u32;
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x8015E69C } else { 0x8015E688 };
            }
            0x8015E688 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8015E694;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E6B4; return;
            }
            0x8015E694 => {
                cyc += 2;
                cur_pc = 0x8015E67C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E69C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E6B4 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015E6F0 } else { 0x8015E6E0 };
            }
            0x8015E6E0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x8015E6F0;
            }
            0x8015E6F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015E710 } else { 0x8015E700 };
            }
            0x8015E700 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x8015E710;
            }
            0x8015E710 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[5] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8015E72C } else { 0x8015E720 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e720(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E720 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                cur_pc = 0x8015E72C;
            }
            0x8015E72C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                let b_taken = p.r[5] != p.r[2];
                cur_pc = if b_taken { 0x8015E748 } else { 0x8015E73C };
            }
            0x8015E73C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x8015E748;
            }
            0x8015E748 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E770;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E770 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E780 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[6] != p.r[2];
                cur_pc = if b_taken { 0x8015E7E8 } else { 0x8015E7A4 };
            }
            0x8015E7A4 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8015E814 } else { 0x8015E7AC };
            }
            0x8015E7AC => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E7CC;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E7CC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8015E7DC } else { 0x8015E7D4 };
            }
            0x8015E7D4 => {
                cyc += 2;
                p.r[31] = 0x8015E7DC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160204; return;
            }
            0x8015E7DC => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x8015E7A4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E7E8 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8015E814 } else { 0x8015E7F0 };
            }
            0x8015E7F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == p.r[6];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8015E80C } else { 0x8015E800 };
            }
            0x8015E800 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x8015E7E8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E80C => {
                cyc += 2;
                p.r[31] = 0x8015E814;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160204; return;
            }
            0x8015E814 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E82C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000000C));
                cur_pc = 0x8015E844;
            }
            0x8015E844 => {
                cyc += 3;
                                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8015E898 } else { 0x8015E850 };
            }
            0x8015E850 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E870;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E870 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x8015E88C } else { 0x8015E878 };
            }
            0x8015E878 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8015E884;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E6B4; return;
            }
            0x8015E884 => {
                cyc += 2;
                cur_pc = 0x8015E844;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E88C => {
                cyc += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x8015E844;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015E898 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e8b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015E8B0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E8C4;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015F094; return;
            }
            0x8015E8C4 => {
                cyc += 10;
                p.r[2] = p.r[16];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D1198;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004CC), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E8EC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015E8FC;
                p.cycles = cyc; p.pc = 0x8015F08C; return;
            }
            0x8015E8FC => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E910 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[19] = p.r[5];
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[19]);
                p.r[2] = p.r[2] ^ p.r[19];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = p.r[2];
                p.r[2] = if p.r[3] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x8015E964 } else { 0x8015E954 };
            }
            0x8015E954 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x8015E964 } else { 0x8015E95C };
            }
            0x8015E95C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015E9C8 } else { 0x8015E964 };
            }
            0x8015E964 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015E970;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015E970 => {
                cyc += 4;
                p.r[16] = 0x801A0000;
                p.r[16] = 0x801A5950;
                p.r[31] = 0x8015E980;
                p.r[4] = 0x801A5950;
                p.cycles = cyc; p.pc = 0x8015EE44; return;
            }
            0x8015E980 => {
                cyc += 3;
                p.r[17] = p.r[19] << 2;
                p.r[31] = 0x8015E98C;
                p.r[4] = p.r[17].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x8013AD34; return;
            }
            0x8015E98C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[4] = p.r[17].wrapping_add(p.r[16]);
                p.r[31] = 0x8015E99C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013AD34; return;
            }
            0x8015E99C => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.r[5] = p.r[16];
                p.r[31] = 0x8015E9AC;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFF6A);
                p.cycles = cyc; p.pc = 0x8015EB04; return;
            }
            0x8015E9AC => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180E9C;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                p.r[31] = 0x8015E9C8;
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8015E9C8 => {
                cyc += 10;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                p.r[2] = p.r[19];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015E9F0 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8015EA3C } else { 0x8015EA0C };
            }
            0x8015EA0C => {
                cyc += 2;
                p.r[31] = 0x8015EA14;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            0x8015EA14 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015EA20;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015EA20 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180E9C;
                p.r[31] = 0x8015EA34;
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8015EA34 => {
                cyc += 2;
                p.r[2] = 0x00000004;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                cur_pc = 0x8015EA3C;
            }
            0x8015EA3C => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EA54 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015EACC; return; }
                cur_pc = 0x8015EA70;
            }
            0x8015EA70 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000005;
                p.r[31] = 0x8015EA84;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015EA84 => {
                cyc += 4;
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EA94;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8015EA94 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8015EC2C;
                p.r[31] = 0x8015EAA4;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015eaa4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015EAA4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015EAB0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015EAB0 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180E9C;
                p.r[31] = 0x8015EAC4;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8015EAC4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                cur_pc = 0x8015EACC;
            }
            0x8015EACC => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EAE4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015EAF4;
                p.cycles = cyc; p.pc = 0x8013A6A4; return;
            }
            0x8015EAF4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EB04 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5];
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.w32(p.r[28].wrapping_add(0x000004C4), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.r[2] = 0x00000005;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000004C0), p.r[6]);
                p.w32(p.r[28].wrapping_add(0x000004B8), 0u32);
                p.r[31] = 0x8015EB34;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015EB34 => {
                cyc += 4;
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EB44;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            0x8015EB44 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8015EC2C;
                p.r[31] = 0x8015EB54;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            0x8015EB54 => {
                cyc += 2;
                p.r[31] = 0x8015EB5C;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x8015EDAC; return;
            }
            0x8015EB5C => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8015EB6C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80145EF8; return;
            }
            0x8015EB6C => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[31] = 0x8015EB7C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80145EF8; return;
            }
            0x8015EB7C => {
                cyc += 5;
                p.r[5] = 0x80180000;
                p.r[5] = (p.ram[0x60383] as i16 as i32) as u32;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015EB90;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8015EB90 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EBA0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5];
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.w32(p.r[28].wrapping_add(0x000004C4), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.r[2] = 0x000000C0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000004C0), p.r[6]);
                p.w32(p.r[28].wrapping_add(0x000004B8), 0u32);
                p.r[31] = 0x8015EBD0;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015EBD0 => {
                cyc += 4;
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EBE0;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            0x8015EBE0 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8015ECD8;
                p.r[31] = 0x8015EBF0;
                p.cycles = cyc; p.pc = 0x80145380; return;
            }
            0x8015EBF0 => {
                cyc += 2;
                p.r[31] = 0x8015EBF8;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x8015EDAC; return;
            }
            0x8015EBF8 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8015EC08;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80145EF8; return;
            }
            0x8015EC08 => {
                cyc += 5;
                p.r[5] = 0x80180000;
                p.r[5] = (p.ram[0x60383] as i16 as i32) as u32;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015EC1C;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8015EC1C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EC2C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015ECBC; return; }
                cur_pc = 0x8015EC44;
            }
            0x8015EC44 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015EC7C; return; }
                cur_pc = 0x8015EC58;
            }
            0x8015EC58 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w8(p.r[29].wrapping_add(0x00000012), 0u32 as u8);
                p.r[31] = 0x8015EC78;
                p.w8(p.r[29].wrapping_add(0x00000011), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8013AD34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ec78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015EC78 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                cur_pc = 0x8015EC7C;
            }
            0x8015EC7C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015ECA8 } else { 0x8015EC94 };
            }
            0x8015EC94 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015ECC4 } else { 0x8015ECA8 };
            }
            0x8015ECA8 => {
                cyc += 2;
                p.r[31] = 0x8015ECB0;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x8015EDAC; return;
            }
            0x8015ECB0 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004B4), p.r[16]);
                cur_pc = 0x8015ECC4;
            }
            0x8015ECBC => {
                cyc += 2;
                p.r[31] = 0x8015ECC4;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x8015EDAC; return;
            }
            0x8015ECC4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015ECD8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015ECE8;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8015ECE8 => {
                cyc += 12;
                p.r[3] = 0x88880000;
                p.r[3] = 0x88888889;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 3) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8015ED9C } else { 0x8015ED18 };
            }
            0x8015ED18 => {
                cyc += 2;
                p.r[31] = 0x8015ED20;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013A6A4; return;
            }
            0x8015ED20 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000005;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8015ED64 } else { 0x8015ED30 };
            }
            0x8015ED30 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015ED9C } else { 0x8015ED38 };
            }
            0x8015ED38 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015ED64 } else { 0x8015ED50 };
            }
            0x8015ED50 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015ED74 } else { 0x8015ED64 };
            }
            0x8015ED64 => {
                cyc += 2;
                p.r[31] = 0x8015ED6C;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x8015EDAC; return;
            }
            0x8015ED6C => {
                cyc += 2;
                cur_pc = 0x8015ED9C;
            }
            0x8015ED74 => {
                cyc += 2;
                p.r[31] = 0x8015ED7C;
                p.r[4] = p.r[29].wrapping_add(0x00000015);
                p.cycles = cyc; p.pc = 0x8013AD34; return;
            }
            0x8015ED7C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8015ED88 } else { 0x8015ED84 };
            }
            0x8015ED84 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                cur_pc = 0x8015ED88;
            }
            0x8015ED88 => {
                cyc += 2;
                p.r[31] = 0x8015ED90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            0x8015ED90 => {
                cyc += 3;
                p.r[4] = 0x00000011;
                p.r[31] = 0x8015ED9C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A874; return;
            }
            0x8015ED9C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EDAC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004C4));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8015EDC8;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8015EDC8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015EDD4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015EAE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015edd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015EDD4 => {
                cyc += 4;
                p.r[4] = p.r[16] & 0xFF;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EDE4;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8015EDE4 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004C4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004B8), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE0C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE14 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE20 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B4));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE2C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE38 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004BC));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE44 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[31] = 0x8015EE58;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015EE68; return;
            }
            0x8015EE58 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015EE68 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = 0x00000001;
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[31] = 0x8015EE9C;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8013A6E4; return;
            }
            0x8015EE9C => {
                cyc += 6;
                p.r[4] = 0x00000013;
                p.r[5] = 0x00000000;
                p.r[17] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17];
                p.r[31] = 0x8015EEB4;
                p.r[21] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            0x8015EEB4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F034; return; }
                cur_pc = 0x8015EEBC;
            }
            0x8015EEBC => {
                cyc += 19;
                p.r[4] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[4] >> 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[4] = p.r[4] & 0xF;
                p.r[16] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[5] >> 4;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5] & 0xF;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[3].wrapping_add(p.r[5]);
                cur_pc = if b_taken { 0x8015EF1C } else { 0x8015EF08 };
            }
            0x8015EF08 => {
                cyc += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D11C0;
                p.r[5] = p.r[16];
                p.r[31] = 0x8015EF1C;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8015EF1C => {
                cyc += 5;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.r[4] = 0x00000014;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EF30;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            0x8015EF30 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F034; return; }
                cur_pc = 0x8015EF38;
            }
            0x8015EF38 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[20], p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.w8(p.r[20].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = if (p.r[19] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000001;
                cur_pc = if b_taken { 0x8015EFD8 } else { 0x8015EF5C };
            }
            0x8015EF5C => {
                cyc += 1;
                p.r[17] = p.r[20].wrapping_add(0x00000004);
                cur_pc = 0x8015EF60;
            }
            0x8015EF60 => {
                cyc += 18;
                p.r[2] = 0x66660000;
                p.r[2] = 0x66666667;
                p.op_mult(p.r[16], p.r[2]);
                p.r[4] = 0x00000014;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = ((p.r[16] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[7] = p.r[3] << 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[16].wrapping_sub(p.r[2]);
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.r[31] = 0x8015EFA8;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[7] as u8);
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            0x8015EFA8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8015F034; return; }
                cur_pc = 0x8015EFB0;
            }
            0x8015EFB0 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[17], p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = if (p.r[19] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8015EF60 } else { 0x8015EFD8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015EFD8 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[18].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x8015F024; return; }
                cur_pc = 0x8015EFF0;
            }
            0x8015EFF0 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F024; return; }
                cur_pc = 0x8015EFF8;
            }
            0x8015EFF8 => {
                cyc += 1;
                p.r[16] = p.r[20];
                p.cycles = cyc; p.pc = 0x8015EFFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015effc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015EFFC => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D11D0;
                p.r[5] = p.r8(p.r[16]) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x8015F018;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8015F018 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015EFFC } else { 0x8015F024 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F024 => {
                cyc += 2;
                p.r[31] = 0x8015F02C;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8013A6E4; return;
            }
            0x8015F02C => {
                cyc += 2;
                p.r[2] = p.r[17];
                cur_pc = 0x8015F064;
            }
            0x8015F034 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F058 } else { 0x8015F048 };
            }
            0x8015F048 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D11EC;
                p.r[31] = 0x8015F058;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8015F058 => {
                cyc += 2;
                p.r[31] = 0x8015F060;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8013A6E4; return;
            }
            0x8015F060 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015F064;
            }
            0x8015F064 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F08C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F094 => {
                cyc += 8;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D1200;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F0B4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015F0C8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015DB28; return;
            }
            0x8015F0C8 => {
                cyc += 9;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D1228;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F0EC => {
                cyc += 9;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000023;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F1EC;
                p.r[2] = 0x00000022;
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = 0x00000023;
                p.w32(p.r[28].wrapping_add(0x000004D8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                cur_pc = 0x8015F110;
            }
            0x8015F110 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[3]);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015F110 } else { 0x8015F12C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F12C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F134 => {
                cyc += 9;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000023;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F1EC;
                p.r[2] = 0x00000022;
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = 0x00000023;
                p.w32(p.r[28].wrapping_add(0x000004D8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                cur_pc = 0x8015F158;
            }
            0x8015F158 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[2].wrapping_add(0x0000006C), 0u32);
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[2].wrapping_add(0x00000068), 0u32);
                p.r[2] = p.r32(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015F158 } else { 0x8015F18C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F18C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F194 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F274; return; }
                cur_pc = 0x8015F1A4;
            }
            0x8015F1A4 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F274; return; }
                cur_pc = 0x8015F1BC;
            }
            0x8015F1BC => {
                cyc += 5;
                p.r[9] = 0x00000001;
                p.r[8] = 0x80180000;
                p.r[8] = 0x8017F1EC;
                p.r[2] = p.r[6] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[8]);
                cur_pc = 0x8015F1D0;
            }
            0x8015F1D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000074));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F260; return; }
                cur_pc = 0x8015F1E8;
            }
            0x8015F1E8 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                p.r[7] = p.r32(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8015F23C } else { 0x8015F20C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f20c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015F20C => {
                cyc += 2;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[4] = p.r[2].wrapping_add(p.r[8]);
                cur_pc = 0x8015F214;
            }
            0x8015F214 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000074));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F254 } else { 0x8015F22C };
            }
            0x8015F22C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8015F214 } else { 0x8015F23C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F23C => {
                cyc += 6;
                p.w32(p.r[7].wrapping_add(0x00000070), p.r[6]);
                p.w32(p.r[7].wrapping_add(0x00000074), p.r[9]);
                p.w32(p.r[7].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[7].wrapping_add(0x0000004C), 0u32);
                cur_pc = 0x8015F274;
            }
            0x8015F254 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004D8), p.r[3]);
                cur_pc = 0x8015F23C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F260 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8015F1D0; return; }
                cur_pc = 0x8015F274;
            }
            0x8015F274 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F27C => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015F2D8 } else { 0x8015F284 };
            }
            0x8015F284 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.w32(p.r[4].wrapping_add(0x00000074), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F2A4 } else { 0x8015F2A0 };
            }
            0x8015F2A0 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                cur_pc = 0x8015F2A4;
            }
            0x8015F2A4 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                p.w32(p.r[28].wrapping_add(0x000004D8), p.r[3]);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x8015F2C0 } else { 0x8015F2BC };
            }
            0x8015F2BC => {
                cyc += 1;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                cur_pc = 0x8015F2C0;
            }
            0x8015F2C0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                cur_pc = 0x8015F2D8;
            }
            0x8015F2D8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F2E0 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8015F32C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015DBB0; return;
            }
            0x8015F32C => {
                cyc += 19;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[22]);
                p.w32(p.r[16].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000068), 0u32);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F378 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[5] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015F39C;
                p.r[6] = p.r[7];
                p.cycles = cyc; p.pc = 0x8015DBB0; return;
            }
            0x8015F39C => {
                cyc += 36;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000068), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F42C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000068));
                p.r[2] = 0x00000063;
                p.w32(p.r[28].wrapping_add(0x00000758), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015F488 } else { 0x8015F460 };
            }
            0x8015F460 => {
                cyc += 8;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[6] = p.r[16].wrapping_add(0x00000058);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8015F480;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015FF64; return;
            }
            0x8015F480 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000068), p.r[2]);
                cur_pc = 0x8015F488;
            }
            0x8015F488 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F658; return; }
                cur_pc = 0x8015F49C;
            }
            0x8015F49C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[2] < 0x0000000F { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[3]);
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F658; return; }
                cur_pc = 0x8015F4B8;
            }
            0x8015F4B8 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001260));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f4dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015F4DC => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8015F4E0;
            }
            0x8015F4E0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015F654 } else { 0x8015F4F0 };
            }
            0x8015F4F0 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[31] = 0x8015F4FC;
                p.cycles = cyc; p.pc = 0x80160958; return;
            }
            0x8015F4FC => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                cur_pc = 0x8015F4E0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F51C => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8015F520;
            }
            0x8015F520 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015F654 } else { 0x8015F530 };
            }
            0x8015F530 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000063;
                cur_pc = if b_taken { 0x8015F558 } else { 0x8015F540 };
            }
            0x8015F540 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F550;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F550 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r[2];
                cur_pc = 0x8015F558;
            }
            0x8015F558 => {
                cyc += 2;
                p.r[31] = 0x8015F560;
                p.cycles = cyc; p.pc = 0x80160958; return;
            }
            0x8015F560 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                cur_pc = 0x8015F520;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F580 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F5A0;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F5A0 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                cur_pc = 0x8015F658;
            }
            0x8015F5B0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F5D0;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F5D0 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[3]);
                cur_pc = 0x8015F658;
            }
            0x8015F5EC => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x8015F5F0;
            }
            0x8015F5F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F654 } else { 0x8015F600 };
            }
            0x8015F600 => {
                cyc += 6;
                p.w32(p.r[2].wrapping_add(0x00000068), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                cur_pc = 0x8015F5F0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F618 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[3]);
                cur_pc = 0x8015F62C;
            }
            0x8015F62C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F654 } else { 0x8015F63C };
            }
            0x8015F63C => {
                cyc += 6;
                p.w32(p.r[2].wrapping_add(0x00000068), p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                cur_pc = 0x8015F62C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F654 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000754), 0u32);
                cur_pc = 0x8015F658;
            }
            0x8015F658 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000754));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015F81C; return; }
                cur_pc = 0x8015F668;
            }
            0x8015F668 => {
                cyc += 2;
                p.r[18] = 0x00000001;
                p.r[19] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8015F670; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f670(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015F670 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000058)) as u32;
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F81C } else { 0x8015F684 };
            }
            0x8015F684 => {
                cyc += 2;
                p.r[31] = 0x8015F68C;
                p.cycles = cyc; p.pc = 0x801607D0; return;
            }
            0x8015F68C => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015F81C } else { 0x8015F69C };
            }
            0x8015F69C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[31] = 0x8015F6C4;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x80160B38; return;
            }
            0x8015F6C4 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[31] = 0x8015F6D0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015FD50; return;
            }
            0x8015F6D0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[31] = 0x8015F6DC;
                p.cycles = cyc; p.pc = 0x80160A2C; return;
            }
            0x8015F6DC => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[2] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015F7FC } else { 0x8015F6FC };
            }
            0x8015F6FC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000012A0));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F720 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                cur_pc = 0x8015F764;
            }
            0x8015F730 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000063;
                cur_pc = if b_taken { 0x8015F74C } else { 0x8015F740 };
            }
            0x8015F740 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                cur_pc = 0x8015F764;
            }
            0x8015F74C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F75C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015F75C => {
                cyc += 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r[2];
                cur_pc = 0x8015F764;
            }
            0x8015F764 => {
                cyc += 2;
                p.r[31] = 0x8015F76C;
                p.cycles = cyc; p.pc = 0x80160958; return;
            }
            0x8015F76C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F780 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[3].wrapping_add(0x00000044), p.r[19]);
                p.w16(p.r[3].wrapping_add(0x00000052), p.r[18] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F7A4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[18]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F7B8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[18]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000044), p.r[18]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F7D4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), 0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F7E8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[19]);
                cur_pc = 0x8015F808;
            }
            0x8015F7FC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), 0u32);
                cur_pc = 0x8015F808;
            }
            0x8015F808 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[18]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015F670;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015F81C => {
                cyc += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60398];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x8015F83C; return; }
                cur_pc = 0x8015F838;
            }
            0x8015F838 => {
                cyc += 1;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.cycles = cyc; p.pc = 0x8015F83C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f83c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015F83C => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60399];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w32(p.r[28].wrapping_add(0x00000764), p.r[7]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015F85C } else { 0x8015F858 };
            }
            0x8015F858 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                cur_pc = 0x8015F85C;
            }
            0x8015F85C => {
                cyc += 7;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x6039A];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w32(p.r[28].wrapping_add(0x00000768), p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[6];
                cur_pc = if b_taken { 0x8015F87C } else { 0x8015F878 };
            }
            0x8015F878 => {
                cyc += 1;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                cur_pc = 0x8015F87C;
            }
            0x8015F87C => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60386];
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015F8A8 } else { 0x8015F8A4 };
            }
            0x8015F8A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015F8A4); return;
            }
            0x8015F8A8 => {
                cyc += 5;
                p.r[4] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000768), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x0000076C), p.r[4]);
                let b_taken = (p.r[5] as i32) >= 0;
                p.op_mult(p.r[4], p.r[5]);
                cur_pc = if b_taken { 0x8015F910 } else { 0x8015F8BC };
            }
            0x8015F8BC => {
                cyc += 8;
                p.r[2] = 0u32.wrapping_sub(p.r[5]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x8015F8E0 } else { 0x8015F8DC };
            }
            0x8015F8DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015F8DC); return;
            }
            0x8015F8E0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015F8F8 } else { 0x8015F8EC };
            }
            0x8015F8EC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015F8F8 } else { 0x8015F8F4 };
            }
            0x8015F8F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015F8F4); return;
            }
            0x8015F8F8 => {
                cyc += 6;
                p.r[2] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[2]);
                cur_pc = 0x8015F954;
            }
            0x8015F910 => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x8015F92C } else { 0x8015F928 };
            }
            0x8015F928 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015F928); return;
            }
            0x8015F92C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015F944 } else { 0x8015F938 };
            }
            0x8015F938 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015F944 } else { 0x8015F940 };
            }
            0x8015F940 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015F940); return;
            }
            0x8015F944 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[2]);
                cur_pc = 0x8015F954;
            }
            0x8015F954 => {
                cyc += 34;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000059)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000770));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[4] = 0x81020000;
                p.r[4] = 0x81020409;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000059)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000774));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[4]);
                p.r[18] = 0x81020000;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[18] = 0x81020409;
                p.r[17] = 0xA57E0000;
                p.r[17] = 0xA57EB503;
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[2]);
                cur_pc = 0x8015F9DC;
            }
            0x8015F9DC => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[5] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015FC80; return; }
                cur_pc = 0x8015F9EC;
            }
            0x8015F9EC => {
                cyc += 31;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000770));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[18]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000774));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[18]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000758));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000064), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015FAE0 } else { 0x8015FA68 };
            }
            0x8015FA68 => {
                cyc += 30;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000760));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000064), p.r[3] as u16);
                cur_pc = 0x8015FAE0;
            }
            0x8015FAE0 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.w32(p.r[4].wrapping_add(0x00000074), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015FC64 } else { 0x8015FB10 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fb10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015FB10 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60394];
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015FC60 } else { 0x8015FB2C };
            }
            0x8015FB2C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000074));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000778), p.r[2]);
                p.r[31] = 0x8015FB48;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8015FB48 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000778));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015FB74 } else { 0x8015FB70 };
            }
            0x8015FB70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015FB70); return;
            }
            0x8015FB74 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015FB8C } else { 0x8015FB80 };
            }
            0x8015FB80 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8015FB8C } else { 0x8015FB88 };
            }
            0x8015FB88 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015FB88); return;
            }
            0x8015FB8C => {
                cyc += 11;
                p.r[2] = p.lo;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60393];
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015FBBC } else { 0x8015FBB8 };
            }
            0x8015FBB8 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000078), 0u32);
                cur_pc = 0x8015FBBC;
            }
            0x8015FBBC => {
                cyc += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000078));
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8015FBF0 } else { 0x8015FBD4 };
            }
            0x8015FBD4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[31] = 0x8015FBE0;
                p.cycles = cyc; p.pc = 0x80138858; return;
            }
            0x8015FBE0 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60393];
                                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = 0x8015FBF0;
            }
            0x8015FBF0 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015FC04 } else { 0x8015FBF8 };
            }
            0x8015FBF8 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w16(p.r[3].wrapping_add(0x00000058), p.r[2] as u16);
                cur_pc = 0x8015FC04;
            }
            0x8015FC04 => {
                cyc += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60393];
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000078));
                p.r[2] = 0u32.wrapping_sub(p.r[6]);
                p.r[4] = p.r[2];
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x8015FC30 } else { 0x8015FC28 };
            }
            0x8015FC28 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000078));
                p.r[2] = p.r[5];
                cur_pc = 0x8015FC30;
            }
            0x8015FC30 => {
                cyc += 6;
                p.w32(p.r[2].wrapping_add(0x00000078), p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000078));
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6];
                cur_pc = if b_taken { 0x8015FC4C } else { 0x8015FC48 };
            }
            0x8015FC48 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000078));
                cur_pc = 0x8015FC4C;
            }
            0x8015FC4C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000078), p.r[3]);
                cur_pc = 0x8015FC64;
            }
            0x8015FC60 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000078), 0u32);
                cur_pc = 0x8015FC64;
            }
            0x8015FC64 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015F9DC; return;
            }
            0x8015FC80 => {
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
            0x8015FCA0 => {
                cyc += 2;
                p.r[5] = 0x00000063;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                cur_pc = 0x8015FCA8;
            }
            0x8015FCA8 => {
                cyc += 3;
                                let b_taken = p.r[3] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015FCDC } else { 0x8015FCB4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fcb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015FCB4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015FCD0 } else { 0x8015FCCC };
            }
            0x8015FCCC => {
                cyc += 1;
                p.r[5] = p.r[4];
                cur_pc = 0x8015FCD0;
            }
            0x8015FCD0 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000030));
                p.cycles = cyc; p.pc = 0x8015FCA8; return;
            }
            0x8015FCDC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FCE4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000006C));
                                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8015FD34 } else { 0x8015FD08 };
            }
            0x8015FD08 => {
                cyc += 2;
                p.r[31] = 0x8015FD10;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801611DC; return;
            }
            0x8015FD10 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8015FD1C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015FDA0; return;
            }
            0x8015FD1C => {
                cyc += 2;
                p.r[31] = 0x8015FD24;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801608E4; return;
            }
            0x8015FD24 => {
                cyc += 4;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000006C));
                                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x8015FD08 } else { 0x8015FD34 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015FD34 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x0000006C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FD50 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015FD94 } else { 0x8015FD60 };
            }
            0x8015FD60 => {
                cyc += 1;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000006C));
                cur_pc = 0x8015FD64;
            }
            0x8015FD64 => {
                cyc += 5;
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015FD84 } else { 0x8015FD78 };
            }
            0x8015FD78 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000030));
                cur_pc = 0x8015FD64;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015FD84 => {
                cyc += 4;
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000034), p.r[4]);
                cur_pc = 0x8015FD98;
            }
            0x8015FD94 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[5]);
                cur_pc = 0x8015FD98;
            }
            0x8015FD98 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FDA0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8015FDBC } else { 0x8015FDB0 };
            }
            0x8015FDB0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.r[3] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x8015FDBC;
            }
            0x8015FDBC => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8015FDD0 } else { 0x8015FDC4 };
            }
            0x8015FDC4 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000006C), 0u32);
                p.cycles = cyc; p.pc = 0x8015FE50; return;
            }
            0x8015FDD0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015FE00 } else { 0x8015FDE0 };
            }
            0x8015FDE0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[2].wrapping_add(0x00000034), 0u32);
                p.cycles = cyc; p.pc = 0x8015FE4C; return;
            }
            0x8015FE00 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015FE28 } else { 0x8015FE10 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fe10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015FE10 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                cur_pc = 0x8015FE50;
            }
            0x8015FE28 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[3].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x00000034), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                cur_pc = 0x8015FE4C;
            }
            0x8015FE4C => {
                cyc += 1;
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                cur_pc = 0x8015FE50;
            }
            0x8015FE50 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FE58 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015FE88;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FE88 => {
                cyc += 2;
                p.r[31] = 0x8015FE90;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015F27C; return;
            }
            0x8015FE90 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FEA4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FEB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000074));
                                p.r[2] = p.r[2] ^ 0x1;
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FEC4 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.r[31] = 0x8015FF08;
                p.r[22] = p.r[7];
                p.cycles = cyc; p.pc = 0x8015DB28; return;
            }
            0x8015FF08 => {
                cyc += 11;
                p.r[4] = p.r[16];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D1228;
                p.r[5] = p.r[20];
                p.r[6] = p.r[21];
                p.r[7] = p.r[22];
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x8015FF34;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.cycles = cyc; p.pc = 0x8015F2E0; return;
            }
            0x8015FF34 => {
                cyc += 12;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015FF64 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = p.r[6];
                cur_pc = if b_taken { 0x8015FFA0 } else { 0x8015FF98 };
            }
            0x8015FF98 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80160058; return;
            }
            0x8015FFA0 => {
                cyc += 4;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8015FFB0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015FFB0 => {
                cyc += 21;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                p.r[16] = p.r[16] << 4;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[17], p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80160004; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

