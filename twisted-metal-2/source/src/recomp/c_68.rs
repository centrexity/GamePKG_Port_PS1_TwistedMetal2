// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801551B8 {
        if v_pc >= 0x8015403C && v_pc <= 0x80154308 { f_8015403c(p); return; }
        if v_pc >= 0x8015430C && v_pc <= 0x801545E4 { f_8015430c(p); return; }
        if v_pc >= 0x80154608 && v_pc <= 0x801548B8 { f_80154608(p); return; }
        if v_pc >= 0x801548C4 && v_pc <= 0x80154BC0 { f_801548c4(p); return; }
        if v_pc >= 0x80154BD4 && v_pc <= 0x80154EAC { f_80154bd4(p); return; }
        if v_pc >= 0x80154EB0 && v_pc <= 0x801551A4 { f_80154eb0(p); return; }
    } else {
        if v_pc >= 0x801551B8 && v_pc <= 0x801553C8 { f_801551b8(p); return; }
        if v_pc >= 0x801553EC && v_pc <= 0x80155510 { f_801553ec(p); return; }
        if v_pc >= 0x80155514 && v_pc <= 0x801557F0 { f_80155514(p); return; }
        if v_pc >= 0x8015580C && v_pc <= 0x80155AE0 { f_8015580c(p); return; }
        if v_pc >= 0x80155AFC && v_pc <= 0x80155DB8 { f_80155afc(p); return; }
        if v_pc >= 0x80155E08 && v_pc <= 0x80155FA4 { f_80155e08(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015403c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015403C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x80154040;
            }
            0x80154040 => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x801540A4 } else { 0x801540A0 };
            }
            0x801540A0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x801540A4;
            }
            0x801540A4 => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x80154108 } else { 0x80154104 };
            }
            0x80154104 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x80154108;
            }
            0x80154108 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80154118 => {
                cyc += 22;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x80154174 } else { 0x80154170 };
            }
            0x80154170 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x80154174;
            }
            0x80154174 => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x801541D8 } else { 0x801541D4 };
            }
            0x801541D4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x801541D8;
            }
            0x801541D8 => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x8015423C } else { 0x80154238 };
            }
            0x80154238 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x8015423C;
            }
            0x8015423C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015424C => {
                cyc += 22;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x801542A8 } else { 0x801542A4 };
            }
            0x801542A4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x801542A8;
            }
            0x801542A8 => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                if b_taken { p.cycles = cyc; p.pc = 0x8015430C; return; }
                cur_pc = 0x80154308;
            }
            0x80154308 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.cycles = cyc; p.pc = 0x8015430C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015430c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015430C => {
                cyc += 24;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[5]);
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
                cur_pc = if b_taken { 0x80154370 } else { 0x8015436C };
            }
            0x8015436C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x80154370;
            }
            0x80154370 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80154380 => {
                cyc += 28;
                p.r[3] = p.r16(p.r[5]) as u32;
                p.r[2] = p.r16(p.r[4]) as u32;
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
                cur_pc = if b_taken { 0x801543F4 } else { 0x801543F0 };
            }
            0x801543F0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x801543F4;
            }
            0x801543F4 => {
                cyc += 30;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6], p.r[2]);
                p.r[3] = p.r16(p.r[5]) as u32;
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
                cur_pc = if b_taken { 0x80154470 } else { 0x8015446C };
            }
            0x8015446C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x80154470;
            }
            0x80154470 => {
                cyc += 30;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r16(p.r[5]) as u32;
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
                cur_pc = if b_taken { 0x801544EC } else { 0x801544E8 };
            }
            0x801544E8 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x801544EC;
            }
            0x801544EC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801544FC => {
                cyc += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[16]);
                                p.op_mult(p.r[3], p.r[2]);
                p.r[17] = p.r[5];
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
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x80154564 => {
                cyc += 3;
                p.r[4] = p.r[2];
                let b_taken = (p.r[4] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80154638; return; }
                cur_pc = 0x80154570;
            }
            0x80154570 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015458C } else { 0x80154588 };
            }
            0x80154588 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80154588); return;
            }
            0x8015458C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801545A4 } else { 0x80154598 };
            }
            0x80154598 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801545A4 } else { 0x801545A0 };
            }
            0x801545A0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801545A0); return;
            }
            0x801545A4 => {
                cyc += 9;
                p.r[2] = p.lo;
                                p.w32(p.r[17], p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801545CC } else { 0x801545C8 };
            }
            0x801545C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801545C8); return;
            }
            0x801545CC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801545E4 } else { 0x801545D8 };
            }
            0x801545D8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801545E4 } else { 0x801545E0 };
            }
            0x801545E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801545E0); return;
            }
            0x801545E4 => {
                cyc += 9;
                p.r[2] = p.lo;
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << 12;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015460C } else { 0x80154608 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154608(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80154608 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80154608); return;
            }
            0x8015460C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80154624 } else { 0x80154618 };
            }
            0x80154618 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80154624 } else { 0x80154620 };
            }
            0x80154620 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80154620); return;
            }
            0x80154624 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x80154644;
            }
            0x80154638 => {
                cyc += 3;
                p.w32(p.r[17], 0u32);
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80154644;
            }
            0x80154644 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015465C => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80154684 } else { 0x80154668 };
            }
            0x80154668 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80154668 } else { 0x80154684 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80154684 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80154690 => {
                cyc += 22;
                p.r[8] = 0x1F800000;
                p.w32(0x1F800000, p.r[16]);
                p.w32(0x1F800004, p.r[17]);
                p.w32(0x1F800008, p.r[18]);
                p.w32(0x1F80000C, p.r[19]);
                p.w32(0x1F800010, p.r[20]);
                p.w32(0x1F800014, p.r[21]);
                p.w32(0x1F800018, p.r[22]);
                p.w32(0x1F80001C, p.r[23]);
                p.w32(0x1F800020, p.r[24]);
                p.w32(0x1F800024, p.r[25]);
                p.w32(0x1F800028, p.r[31]);
                p.w32(0x1F80002C, p.r[30]);
                p.w32(0x1F800030, p.r[28]);
                p.w32(0x1F800034, p.r[29]);
                p.w32(0x1F800040, p.r[4]);
                p.w32(0x1F80004C, p.r[5]);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[9] = 0x1F800000;
                p.w32(0x1F80003C, p.r[17]);
                p.r[9] = 0x1F8000A4;
                p.w32(0x1F800048, 0u32);
                cur_pc = 0x801546E8;
            }
            0x801546E8 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.w32(p.r[8].wrapping_add(0x00000050), p.r[6]);
                if b_taken { p.cycles = cyc; p.pc = 0x80154DF4; return; }
                cur_pc = 0x801546F0;
            }
            0x801546F0 => {
                cyc += 25;
                p.r[16] = p.r32(p.r[9]);
                p.r[21] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[17] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[18] = 0x00000003;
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
                if b_taken { p.cycles = cyc; p.pc = 0x80154DF4; return; }
                cur_pc = 0x80154754;
            }
            0x80154754 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x801549A4; return; }
                cur_pc = 0x8015475C;
            }
            0x8015475C => {
                cyc += 31;
                p.r[21] = 0x0000000C;
                p.w32(p.r[8].wrapping_add(0x00000058), p.r[21]);
                p.r[21] = p.r32(p.r[12]);
                p.r[22] = p.r32(p.r[13]);
                p.r[23] = p.r32(p.r[14]);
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
                p.r[2] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80154E30; return;
            }
            0x801547D8 => {
                cyc += 5;
                p.r[17] = p.r32(p.r[16]);
                                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x80154894 } else { 0x801547EC };
            }
            0x801547EC => {
                cyc += 42;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[13] = p.r[13].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000004);
                p.r[21] = p.r32(p.r[12]);
                p.r[22] = p.r32(p.r[13]);
                p.r[23] = p.r32(p.r[14]);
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
                p.r[2] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80154E30; return;
            }
            0x80154894 => {
                cyc += 9;
                p.r[17] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[20] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18] >> 19;
                p.r[12] = p.r[17].wrapping_add(0x00000004);
                p.r[21] = if p.r[20] < 0x00000002 { 1 } else { 0 };
                p.r[13] = p.r[12].wrapping_add(p.r[11]);
                let b_taken = p.r[21] == 0u32;
                p.r[18] = p.r[18] & 0x7;
                if b_taken { p.cycles = cyc; p.pc = 0x801548C4; return; }
                cur_pc = 0x801548B8;
            }
            0x801548B8 => {
                cyc += 3;
                p.r[18] = if p.r[18] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[18] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80154DB0 } else { 0x801548C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801548c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801548C4 => {
                cyc += 48;
                p.r[14] = p.r[13].wrapping_add(p.r[11]);
                p.r[21] = p.r32(p.r[12]);
                p.r[22] = p.r32(p.r[13]);
                p.r[23] = p.r32(p.r[14]);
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
                cur_pc = 0x80154984;
            }
            0x80154984 => {
                cyc += 6;
                p.r[5] = p.r[29].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[20] = p.r[20] | p.r[5];
                p.r[31] = 0x8015499C;
                p.r[2] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80154E30; return;
            }
            0x8015499C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80154DC4; return;
            }
            0x801549A4 => {
                cyc += 48;
                p.r[15] = p.r[14].wrapping_add(p.r[11]);
                p.r[21] = 0x00000010;
                p.w32(p.r[8].wrapping_add(0x00000058), p.r[21]);
                p.r[17] = p.r32(p.r[12]);
                p.r[18] = p.r32(p.r[13]);
                p.r[19] = p.r32(p.r[14]);
                p.r[20] = p.r32(p.r[15]);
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
                cur_pc = 0x80154A64;
            }
            0x80154A64 => {
                cyc += 10;
                p.r[4] = p.r[22] & 0xFFFF;
                p.r[5] = p.r[2].wrapping_add(p.r[4]);
                p.r[6] = p.r[23].wrapping_add(p.r[3]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = p.r[5] | p.r[6];
                p.w32(p.r[8].wrapping_add(0x00000088), p.r[6]);
                p.r[31] = 0x80154A8C;
                p.r[2] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80155088; return;
            }
            0x80154A8C => {
                cyc += 5;
                p.r[17] = p.r32(p.r[16]);
                                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80154BD4; return; }
                cur_pc = 0x80154AA0;
            }
            0x80154AA0 => {
                cyc += 48;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[13] = p.r[13].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000004);
                p.r[15] = p.r[15].wrapping_add(0x00000004);
                p.r[17] = p.r32(p.r[12]);
                p.r[18] = p.r32(p.r[13]);
                p.r[19] = p.r32(p.r[14]);
                p.r[20] = p.r32(p.r[15]);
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
                cur_pc = 0x80154B60;
            }
            0x80154B60 => {
                cyc += 24;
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
                p.r[2] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80155088; return;
            }
            0x80154BC0 => {
                cyc += 5;
                p.r[21] = (p.r16(p.r[12].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[5] = p.r[25].wrapping_add(0x0000000C);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[21] as u16);
                p.r[5] = p.r[7].wrapping_add(0x0000000C);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[21] as u16);
                p.cycles = cyc; p.pc = 0x80154BD4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154bd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80154BD4 => {
                cyc += 9;
                p.r[17] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[20] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18] >> 19;
                p.r[12] = p.r[17].wrapping_add(0x00000004);
                p.r[21] = if p.r[20] < 0x00000002 { 1 } else { 0 };
                p.r[13] = p.r[12].wrapping_add(p.r[11]);
                let b_taken = p.r[21] == 0u32;
                p.r[18] = p.r[18] & 0x7;
                cur_pc = if b_taken { 0x80154C04 } else { 0x80154BF8 };
            }
            0x80154BF8 => {
                cyc += 3;
                p.r[18] = if p.r[18] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x80154DB0 } else { 0x80154C04 };
            }
            0x80154C04 => {
                cyc += 48;
                p.r[14] = p.r[13].wrapping_add(p.r[11]);
                p.r[15] = p.r[14].wrapping_add(p.r[11]);
                p.r[17] = p.r32(p.r[12]);
                p.r[18] = p.r32(p.r[13]);
                p.r[19] = p.r32(p.r[14]);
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
                cur_pc = 0x80154CC4;
            }
            0x80154CC4 => {
                cyc += 57;
                p.r[20] = p.r32(p.r[15]);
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
                p.r[2] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80155088; return;
            }
            0x80154DA8 => {
                cyc += 2;
                cur_pc = 0x80154DC4;
            }
            0x80154DB0 => {
                cyc += 5;
                p.r[21] = p.r32(p.r[12]);
                                p.w32(p.r[24].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[25].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[21]);
                cur_pc = 0x80154DC4;
            }
            0x80154DC4 => {
                cyc += 2;
                p.r[31] = 0x80154DCC;
                p.cycles = cyc; p.pc = 0x80154E84; return;
            }
            0x80154DCC => {
                cyc += 5;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000048));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000050));
                p.r[18] = 0x00000046;
                let b_taken = p.r[17] != p.r[18];
                p.r[9] = p.r[9].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x80154DE4 } else { 0x80154DE0 };
            }
            0x80154DE0 => {
                cyc += 1;
                p.r[9] = p.r32(p.r[8].wrapping_add(0x0000004C));
                cur_pc = 0x80154DE4;
            }
            0x80154DE4 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[8].wrapping_add(0x00000048), p.r[17]);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x801546E8; return;
            }
            0x80154DF4 => {
                cyc += 15;
                p.r[16] = p.r32(p.r[8]);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80154E30 => {
                cyc += 21;
                p.r[17] = p.r[24].wrapping_add(p.r[2]);
                p.w32(p.r[17], p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[22]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[18]);
                p.r[17] = p.r[25].wrapping_add(p.r[2]);
                p.w32(p.r[17], p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[20]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[23]);
                p.r[17] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[17], p.r[19]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[20]);
                p.r[17] = p.r[17].wrapping_add(p.r[11]);
                p.w32(p.r[17], p.r[18]);
                p.w32(p.r[13], p.r[20]);
                let j_tgt = p.r[31];
                p.w32(p.r[14], p.r[18]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80154E84 => {
                cyc += 6;
                p.r[19] = (p.r8(p.r[16]) as i8 as i32) as u32;
                p.r[17] = (p.r16(p.r[9].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[18] = p.r[17];
                let b_taken = (p.r[19] as i32) < 0;
                cur_pc = if b_taken { 0x80154EA4 } else { 0x80154E9C };
            }
            0x80154E9C => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80154FFC; return; }
                cur_pc = 0x80154EA4;
            }
            0x80154EA4 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80154EB0; return; }
                cur_pc = 0x80154EAC;
            }
            0x80154EAC => {
                cyc += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[17]);
                p.cycles = cyc; p.pc = 0x80154EB0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80154eb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80154EB0 => {
                cyc += 48;
                p.r[21] = p.r[10] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[21]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.w32(p.r[20], p.r[21]);
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[22]);
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[23]);
                p.r[3] = p.r32(p.r[2]);
                p.r[18] = p.r[18] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[4] = 0x00000002;
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[20], p.r[5]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[4] as u8);
                p.w32(p.r[3], p.r[20]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                p.r[4] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[10] = p.r[10].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[4], p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[4]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[24], p.r[5]);
                p.w8(p.r[24].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[24]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[25], p.r[5]);
                p.w8(p.r[25].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[25]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[7], p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[7]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                let b_taken = (p.r[17] as i32) >= 0;
                cur_pc = if b_taken { 0x80154F80 } else { 0x80154F70 };
            }
            0x80154F70 => {
                cyc += 4;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000074));
                cur_pc = 0x80154F8C;
            }
            0x80154F80 => {
                cyc += 3;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000068));
                cur_pc = 0x80154F8C;
            }
            0x80154F8C => {
                cyc += 5;
                p.w32(p.r[20], p.r[21]);
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[22]);
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[23]);
                let b_taken = (p.r[19] as i32) >= 0;
                cur_pc = if b_taken { 0x80154FD0 } else { 0x80154FA0 };
            }
            0x80154FA0 => {
                cyc += 12;
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000044));
                p.r[21] = p.r[16].wrapping_add(0x00000010);
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000058));
                p.r[4] = p.r[22] >> 28;
                p.r[4] = p.r[4] & 0x7;
                p.r[4] = p.r[4] << 2;
                p.r[21] = p.r[21].wrapping_add(p.r[4]);
                p.r[21] = p.r[21].wrapping_add(p.r[23]);
                p.r[22] = p.r32(p.r[21]);
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000054));
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[22]);
                p.w8(p.r[20].wrapping_add(0x00000004), p.r[23] as u8);
                cur_pc = 0x80154FD0;
            }
            0x80154FD0 => {
                cyc += 11;
                p.r[4] = 0x00000002;
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[20], p.r[5]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[4] as u8);
                p.w32(p.r[3], p.r[20]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[20]);
                cur_pc = 0x80155080;
            }
            0x80154FFC => {
                cyc += 33;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000040));
                p.r[21] = p.r[10] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[21]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[20]);
                p.r[4] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[10] = p.r[10].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r32(p.r[2]);
                p.r[17] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[4], p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[4]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[24], p.r[5]);
                p.w8(p.r[24].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[24]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[25], p.r[5]);
                p.w8(p.r[25].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[25]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                p.r[5] = p.r32(p.r[3]);
                p.r[6] = (p.r8(p.r[3].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[7], p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000003), p.r[10] as u8);
                p.w32(p.r[3], p.r[7]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[6] as u8);
                cur_pc = 0x80155080;
            }
            0x80155080 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155088 => {
                cyc += 33;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x0000007C));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000084));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000088));
                p.r[5] = p.r[24].wrapping_add(p.r[2]);
                p.w32(p.r[5], p.r[21]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[19]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[3]);
                p.r[5] = p.r[25].wrapping_add(p.r[2]);
                p.w32(p.r[5], p.r[22]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[23]);
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[5], p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[23]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.w32(p.r[5], p.r[20]);
                p.w32(p.r[13], p.r[22]);
                p.w32(p.r[14], p.r[21]);
                let j_tgt = p.r[31];
                p.w32(p.r[15], p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015510C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E8EE, 0u32);
                p.r[31] = 0x80155124;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x80155124 => {
                cyc += 7;
                p.r[4] = 0xF2000000;
                p.r[4] = 0xF2000002;
                p.r[5] = 0x00000002;
                p.r[7] = 0x80150000;
                p.r[7] = 0x801553A8;
                p.r[31] = 0x80155140;
                p.r[6] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80147D48; return;
            }
            0x80155140 => {
                cyc += 4;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69460, p.r[2]);
                p.r[31] = 0x80155150;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x80155150 => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x69460];
                p.r[31] = 0x80155160;
                p.cycles = cyc; p.pc = 0x80147D58; return;
            }
            0x80155160 => {
                cyc += 5;
                p.r[4] = 0xF2000000;
                p.r[4] = 0xF2000002;
                p.r[5] = 0x0000FFFF;
                p.r[31] = 0x80155174;
                p.r[6] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80155444; return;
            }
            0x80155174 => {
                cyc += 3;
                p.r[4] = 0xF2000000;
                p.r[31] = 0x80155180;
                p.r[4] = 0xF2000002;
                p.cycles = cyc; p.pc = 0x8015551C; return;
            }
            0x80155180 => {
                cyc += 9;
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FAFF, 0u32);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69461, p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801551A4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0xF2000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801551B8;
                p.r[4] = 0xF2000002;
                p.cycles = cyc; p.pc = 0x80155554; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801551b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801551B8 => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x69460];
                p.r[31] = 0x801551C8;
                p.cycles = cyc; p.pc = 0x80155434; return;
            }
            0x801551C8 => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x69460];
                p.r[31] = 0x801551D8;
                p.cycles = cyc; p.pc = 0x80155424; return;
            }
            0x801551D8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801551E8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0xF2000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801551FC;
                p.r[4] = 0xF2000002;
                p.cycles = cyc; p.pc = 0x801554E4; return;
            }
            0x801551FC => {
                cyc += 6;
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7E8EE];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155214 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80155224;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80155224 => {
                cyc += 21;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FB01];
                p.r[3] = 0x000089ED;
                p.r[4] = 0xED930000;
                p.r[4] = 0xED93B971;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.op_multu(p.r[3], p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FB02, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FB01, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FB00, p.r[5]);
                p.r[6] = p.hi;
                p.r[2] = p.r[6] >> 16;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 0, p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80155280 } else { 0x80155278 };
            }
            0x80155278 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 0, p.r[2] as u16);
                cur_pc = 0x80155280;
            }
            0x80155280 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5FAFE] as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x801552A0 } else { 0x80155298 };
            }
            0x80155298 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 0, p.r[2] as u16);
                cur_pc = 0x801552A0;
            }
            0x801552A0 => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = (p.ram[0x5FAFE] as i16 as i32) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x69461];
                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801552C4 } else { 0x801552C0 };
            }
            0x801552C0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801552C0); return;
            }
            0x801552C4 => {
                cyc += 6;
                p.r[2] = p.lo;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 16, p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801552E4 } else { 0x801552DC };
            }
            0x801552DC => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 16, p.r[2] as u16);
                cur_pc = 0x801552E4;
            }
            0x801552E4 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FAFF];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FAFF, p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015530C => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FAFE, 0, p.r[4] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015531C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5FAFE] as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015532C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = ((p.ram[0x5FAFE] >> 16) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015533C => {
                cyc += 13;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FB00];
                p.r[4] = 0x10620000;
                p.r[4] = 0x10624DD3;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_multu(p.r[2], p.r[4]);
                p.r[5] = p.hi;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5] >> 6;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155370 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FAFF];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155380 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80155390;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80155390 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FB01, p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801553A8 => {
                cyc += 8;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E8EE];
                p.r[3] = 0x0000FFFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E8EE, p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801553C8 => {
                cyc += 9;
                p.r[2] = 0x000089ED;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = 0xED930000;
                p.r[2] = 0xED93B971;
                p.op_multu(p.r[4], p.r[2]);
                p.r[5] = p.hi;
                p.r[3] = p.r[5] >> 16;
                let b_taken = (p.r[3] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80155418 } else { 0x801553EC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801553ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801553EC => {
                cyc += 6;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x69461];
                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80155408 } else { 0x80155404 };
            }
            0x80155404 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80155404); return;
            }
            0x80155408 => {
                cyc += 4;
                p.r[3] = p.lo;
                                let b_taken = (p.r[3] as i32) > 0;
                cur_pc = if b_taken { 0x8015541C } else { 0x80155418 };
            }
            0x80155418 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x8015541C;
            }
            0x8015541C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155424 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000009;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155434 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000000D;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155444 => {
                cyc += 4;
                p.r[8] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0x00000048;
                cur_pc = if b_taken { 0x8015545C } else { 0x80155454 };
            }
            0x80155454 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x801554DC;
            }
            0x8015545C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FB04];
                p.r[3] = p.r[8] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[8] < 0x00000002 { 1 } else { 0 };
                p.w16(p.r[3].wrapping_add(0x00000004), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[5] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0x10;
                cur_pc = if b_taken { 0x8015549C } else { 0x80155480 };
            }
            0x80155480 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0x1;
                cur_pc = if b_taken { 0x8015548C } else { 0x80155488 };
            }
            0x80155488 => {
                cyc += 1;
                p.r[7] = 0x00000049;
                cur_pc = 0x8015548C;
            }
            0x8015548C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] & 0x1000;
                cur_pc = if b_taken { 0x801554B8 } else { 0x80155494 };
            }
            0x80155494 => {
                cyc += 2;
                p.r[7] = p.r[7] | 0x100;
                cur_pc = 0x801554B8;
            }
            0x8015549C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = p.r[6] & 0x1000;
                cur_pc = if b_taken { 0x801554B8 } else { 0x801554A8 };
            }
            0x801554A8 => {
                cyc += 3;
                p.r[2] = p.r[6] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] & 0x1000;
                cur_pc = if b_taken { 0x801554B8 } else { 0x801554B4 };
            }
            0x801554B4 => {
                cyc += 1;
                p.r[7] = 0x00000248;
                cur_pc = 0x801554B8;
            }
            0x801554B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[8] << 4;
                cur_pc = if b_taken { 0x801554C4 } else { 0x801554C0 };
            }
            0x801554C0 => {
                cyc += 1;
                p.r[7] = p.r[7] | 0x10;
                cur_pc = 0x801554C4;
            }
            0x801554C4 => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5FB04];
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[7] as u16);
                cur_pc = 0x801554DC;
            }
            0x801554DC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801554E4 => {
                cyc += 4;
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] << 4;
                cur_pc = if b_taken { 0x80155510 } else { 0x801554F4 };
            }
            0x801554F4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FB04];
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.cycles = cyc; p.pc = 0x80155514; return;
            }
            0x80155510 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155514; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155514(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80155514 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015551C => {
                cyc += 14;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[4] = p.r[2] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FB03];
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017EC14;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = p.r32(p.r[1]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                p.r[3] = p.r[3] | p.r[4];
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155554 => {
                cyc += 14;
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[4] = p.r[4] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FB03];
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017EC14;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = !p.r[2];
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015558C => {
                cyc += 4;
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801555B8 } else { 0x8015559C };
            }
            0x8015559C => {
                cyc += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5FB04];
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3], 0u32 as u16);
                cur_pc = 0x801555BC;
            }
            0x801555B8 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x801555BC;
            }
            0x801555BC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801555C4 => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801555FC => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155634 => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC50));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015566C => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801556A4 => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801556DC => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC48));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155714 => {
                cyc += 22;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000074C));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC54));
                                p.w32(p.r[4], p.r[2]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000074C));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC58));
                                p.w32(p.r[5], p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015576C => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80181120;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = 0x80181110;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x80155794;
            }
            0x80155794 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801557DC } else { 0x801557A4 };
            }
            0x801557A4 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801557D0 } else { 0x801557CC };
            }
            0x801557CC => {
                cyc += 1;
                p.w32(p.r[16], 0u32);
                cur_pc = 0x801557D0;
            }
            0x801557D0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801557DC;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80155B30; return;
            }
            0x801557DC => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80155794 } else { 0x801557F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801557F0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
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

pub fn f_8015580c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015580C => {
                cyc += 10;
                p.r[7] = 0x00000000;
                p.r[8] = 0x00000001;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180DDC;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80181120;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80181118;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80181110;
                cur_pc = 0x80155834;
            }
            0x80155834 => {
                cyc += 11;
                p.w32(p.r[3], 0u32);
                p.w32(p.r[4], 0u32);
                p.w32(p.r[5], p.r[8]);
                p.w32(p.r[6], 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80155834 } else { 0x80155860 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80155860 => {
                cyc += 10;
                p.w32(p.r[28].wrapping_add(0x00000738), 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE53, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE52, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE51, 0u32);
                p.w32(p.r[28].wrapping_add(0x00000414), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155888 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r[6];
                p.r[2] = if (p.r[30] as i32) < 2 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x801558E0 } else { 0x801558C8 };
            }
            0x801558C8 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D10E0;
                p.r[31] = 0x801558D8;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x801558D8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80155AFC; return;
            }
            0x801558E0 => {
                cyc += 36;
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[3] = p.r[30] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2], p.r[23]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181118;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[23] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 5;
                p.w32(p.r[3], p.r[16]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[20] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[21] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0xFFFFEC64));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[19] = p.r32(p.r[1].wrapping_add(0xFFFFEC68));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[17] = p.r32(p.r[1].wrapping_add(0xFFFFEC54));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[22] = p.r32(p.r[1].wrapping_add(0xFFFFEC58));
                p.r[5] = p.r[18];
                p.r[6] = p.r[19];
                p.r[7] = p.r[20];
                p.r[31] = 0x80155970;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x80155970 => {
                cyc += 6;
                p.r[4] = p.r[16].wrapping_add(0x000000EC);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = p.r[17];
                p.r[31] = 0x80155988;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x80155988 => {
                cyc += 3;
                p.r[2] = 0x00000280;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000090);
                cur_pc = if b_taken { 0x801559BC } else { 0x80155994 };
            }
            0x80155994 => {
                cyc += 5;
                p.r[5] = p.r[18];
                p.r[6] = p.r[19];
                p.r[7] = p.r[20];
                p.r[31] = 0x801559A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x801559A8 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000280;
                cur_pc = 0x801559E0;
            }
            0x801559BC => {
                cyc += 5;
                p.r[5] = p.r[18].wrapping_add(p.r[17]);
                p.r[6] = p.r[19];
                p.r[7] = p.r[20];
                p.r[31] = 0x801559D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x801559D0 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[7] = p.r[5];
                cur_pc = 0x801559E0;
            }
            0x801559E0 => {
                cyc += 2;
                p.r[31] = 0x801559E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x801559E8 => {
                cyc += 8;
                p.r[2] = p.r[23] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                p.r[31] = 0x80155A08;
                p.cycles = cyc; p.pc = 0x8014A274; return;
            }
            0x80155A08 => {
                cyc += 7;
                p.r[4] = p.r[20] >> 31;
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[5] = p.r[21] >> 31;
                p.r[5] = p.r[21].wrapping_add(p.r[5]);
                p.r[31] = 0x80155A24;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x8014A25C; return;
            }
            0x80155A24 => {
                cyc += 33;
                p.r[2] = 0x00000001;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AB944;
                p.w8(p.r[16].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x000000A8), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000026), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000A6), 0u32 as u8);
                p.r[2] = p.ram[0x6AE51];
                                p.w8(p.r[16].wrapping_add(0x00000029), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE52];
                                p.w8(p.r[16].wrapping_add(0x0000002A), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE53];
                                p.w8(p.r[16].wrapping_add(0x0000002B), p.r[2] as u8);
                p.r[2] = p.ram[0x6AE51];
                                p.w8(p.r[16].wrapping_add(0x000000A9), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE52];
                                p.w8(p.r[16].wrapping_add(0x000000AA), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE53];
                                p.w8(p.r[16].wrapping_add(0x000000AB), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80155AB4 } else { 0x80155AA8 };
            }
            0x80155AA8 => {
                cyc += 2;
                p.r[31] = 0x80155AB0;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80155AB0 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000738), p.r[2]);
                cur_pc = 0x80155AB4;
            }
            0x80155AB4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[3] = p.r[30] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80155AE0 } else { 0x80155AD4 };
            }
            0x80155AD4 => {
                cyc += 2;
                p.r[31] = 0x80155ADC;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80155ADC => {
                cyc += 1;
                p.w32(p.r[16], p.r[2]);
                cur_pc = 0x80155AE0;
            }
            0x80155AE0 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                p.r[4] = p.r[23];
                p.r[5] = p.r[30];
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80155AFC;
                p.cycles = cyc; p.pc = 0x80155B30; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155afc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80155AFC => {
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
            0x80155B30 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[4]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017EC44;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[31] = 0x80155B74;
                p.r[19] = p.r[5];
                p.cycles = cyc; p.pc = 0x8014A274; return;
            }
            0x80155B74 => {
                cyc += 7;
                p.r[2] = p.r[17] >> 31;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[17] as i32) >> 1) as u32;
                p.r[2] = p.r[18] >> 31;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[31] = 0x80155B90;
                p.r[5] = ((p.r[18] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x8014A25C; return;
            }
            0x80155B90 => {
                cyc += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017EC24;
                p.w16_ram(0x5FB09, 0, p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002C)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FB0B, 16, p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                p.r[19] = p.r[19] << 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FB0C, 16, p.r[2] as u16);
                p.r[6] = 0x801A0000;
                p.r[6] = 0x801A5188;
                p.r[2] = p.ram[0x5FB09];
                p.r[4] = p.ram[0x5FB0A];
                p.r[5] = p.ram[0x5FB0B];
                p.w32_ram(0x69462, p.r[2]);
                p.w32_ram(0x69463, p.r[4]);
                p.w32_ram(0x69464, p.r[5]);
                p.r[2] = p.ram[0x5FB0C];
                p.r[4] = p.ram[0x5FB0D];
                p.r[5] = p.ram[0x5FB0E];
                p.w32_ram(0x69465, p.r[2]);
                p.w32_ram(0x69466, p.r[4]);
                p.w32_ram(0x69467, p.r[5]);
                p.r[2] = p.ram[0x5FB0F];
                p.r[4] = p.ram[0x5FB10];
                p.w32_ram(0x69468, p.r[2]);
                p.w32_ram(0x69469, p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                cur_pc = 0x80155C50;
            }
            0x80155C50 => {
                cyc += 87;
                                p.w16(p.r[3].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x00000054), 0u32);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x00000058), 0u32);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x0000005C), 0u32);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000066), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000062), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000068), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000054)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000064), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x00000078), 0u32);
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x0000007C), 0u32);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[28].wrapping_add(0x00000410), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155DAC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000410));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155DB8 => {
                cyc += 20;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFD8);
                p.op_mult(p.r[2], p.r[3]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x80180000;
                p.r[19] = 0x80181120;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = 0x80181110;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x00000410), p.r[4]);
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 1) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80155E08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155e08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80155E08 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80155E24 } else { 0x80155E18 };
            }
            0x80155E18 => {
                cyc += 2;
                p.r[31] = 0x80155E20;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80155B30; return;
            }
            0x80155E20 => {
                cyc += 1;
                p.w32(p.r[19], p.r[17]);
                cur_pc = 0x80155E24;
            }
            0x80155E24 => {
                cyc += 5;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80155E08 } else { 0x80155E38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80155E38 => {
                cyc += 16;
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                                p.w32(p.r[28].wrapping_add(0x00000410), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155E78 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80155E80 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF30);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[22]);
                p.r[22] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[16]);
                p.r[16] = p.r[22] << 2;
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[21]);
                p.r[21] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[17]);
                p.r[3] = p.r32(p.r[21]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80155F68 } else { 0x80155EC8 };
            }
            0x80155EC8 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[6] = 0x00000003;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155EE0;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x80155EE0 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[6] = 0x00000003;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80155EF8;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x80155EF8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000010));
                p.r[6] = 0x00000003;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155F18;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x80155F18 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000010));
                p.r[6] = 0x00000003;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80155F38;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x80155F38 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000740));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000740));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC8);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                cur_pc = 0x80155F68;
            }
            0x80155F68 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[2]);
                p.r[31] = 0x80155F80;
                p.r[20] = p.r[16].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x80155F80 => {
                cyc += 4;
                p.r[19] = p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x000000A0);
                p.r[31] = 0x80155F90;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80155F90 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155FA4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80155FA4 => {
                cyc += 35;
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC6C)) as u32;
                p.r[17] = 0x801A0000;
                p.r[17] = 0x801A5188;
                p.w16_ram(0x69462, 0, p.r[2] as u16);
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC70)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69464, 16, p.r[2] as u16);
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC6E)) as u32;
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69465, 16, p.r[2] as u16);
                p.r[31] = 0x80156030;
                p.r[4] = 0x801A5188;
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

