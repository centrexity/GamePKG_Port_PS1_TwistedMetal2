// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DEFA8 {
        if v_pc < 0x800DE860 {
            if v_pc >= 0x800DE004 && v_pc <= 0x800DE194 { f_800de004(p); return; }
            if v_pc >= 0x800DE1AC && v_pc <= 0x800DE330 { f_800de1ac(p); return; }
            if v_pc >= 0x800DE340 && v_pc <= 0x800DE544 { f_800de340(p); return; }
            if v_pc >= 0x800DE54C && v_pc <= 0x800DE6E4 { f_800de54c(p); return; }
            if v_pc >= 0x800DE6F0 && v_pc <= 0x800DE84C { f_800de6f0(p); return; }
        } else {
            if v_pc >= 0x800DE860 && v_pc <= 0x800DE994 { f_800de860(p); return; }
            if v_pc >= 0x800DE9A8 && v_pc <= 0x800DEB04 { f_800de9a8(p); return; }
            if v_pc >= 0x800DEB20 && v_pc <= 0x800DEC80 { f_800deb20(p); return; }
            if v_pc >= 0x800DEC88 && v_pc <= 0x800DEE8C { f_800dec88(p); return; }
            if v_pc >= 0x800DEE94 && v_pc <= 0x800DEFA0 { f_800dee94(p); return; }
        }
    } else {
        if v_pc < 0x800DF798 {
            if v_pc >= 0x800DEFA8 && v_pc <= 0x800DF140 { f_800defa8(p); return; }
            if v_pc >= 0x800DF148 && v_pc <= 0x800DF244 { f_800df148(p); return; }
            if v_pc >= 0x800DF248 && v_pc <= 0x800DF33C { f_800df248(p); return; }
            if v_pc >= 0x800DF348 && v_pc <= 0x800DF5BC { f_800df348(p); return; }
            if v_pc >= 0x800DF5C4 && v_pc <= 0x800DF788 { f_800df5c4(p); return; }
        } else {
            if v_pc >= 0x800DF798 && v_pc <= 0x800DF8E8 { f_800df798(p); return; }
            if v_pc >= 0x800DF900 && v_pc <= 0x800DFADC { f_800df900(p); return; }
            if v_pc >= 0x800DFAEC && v_pc <= 0x800DFC58 { f_800dfaec(p); return; }
            if v_pc >= 0x800DFC74 && v_pc <= 0x800DFD94 { f_800dfc74(p); return; }
            if v_pc >= 0x800DFDA0 && v_pc <= 0x800DFF4C { f_800dfda0(p); return; }
            if v_pc >= 0x800DFF5C && v_pc <= 0x800DFFFC { f_800dff5c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800de004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE004 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800DE1B0; return;
            }
            0x800DE010 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE1AC; return; }
                cur_pc = 0x800DE020;
            }
            0x800DE020 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE058 } else { 0x800DE038 };
            }
            0x800DE038 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800DE058 } else { 0x800DE04C };
            }
            0x800DE04C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[3] as u8);
                cur_pc = 0x800DE05C;
            }
            0x800DE058 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x800DE05C;
            }
            0x800DE05C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE08C } else { 0x800DE06C };
            }
            0x800DE06C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DE0B8 } else { 0x800DE08C };
            }
            0x800DE08C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE1B0; return; }
                cur_pc = 0x800DE09C;
            }
            0x800DE09C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE1B0; return; }
                cur_pc = 0x800DE0B8;
            }
            0x800DE0B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE1B0; return; }
                cur_pc = 0x800DE0C8;
            }
            0x800DE0C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE0EC } else { 0x800DE0D8 };
            }
            0x800DE0D8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800DE110 } else { 0x800DE0EC };
            }
            0x800DE0EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE16C } else { 0x800DE0FC };
            }
            0x800DE0FC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DE16C } else { 0x800DE110 };
            }
            0x800DE110 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x800DE148 } else { 0x800DE144 };
            }
            0x800DE144 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DE144); return;
            }
            0x800DE148 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DE160 } else { 0x800DE154 };
            }
            0x800DE154 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DE160 } else { 0x800DE15C };
            }
            0x800DE15C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DE15C); return;
            }
            0x800DE160 => {
                cyc += 3;
                p.r[2] = p.lo;
                                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                cur_pc = 0x800DE16C;
            }
            0x800DE16C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE194 } else { 0x800DE17C };
            }
            0x800DE17C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800DE1B0; return;
            }
            0x800DE194 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800DE1B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de1ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE1AC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                cur_pc = 0x800DE1B0;
            }
            0x800DE1B0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE2C4 } else { 0x800DE1C0 };
            }
            0x800DE1C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE2C4 } else { 0x800DE1D0 };
            }
            0x800DE1D0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE2C4 } else { 0x800DE1E0 };
            }
            0x800DE1E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE2C4 } else { 0x800DE1F0 };
            }
            0x800DE1F0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x800DE220 } else { 0x800DE21C };
            }
            0x800DE21C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DE21C); return;
            }
            0x800DE220 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DE238 } else { 0x800DE22C };
            }
            0x800DE22C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DE238 } else { 0x800DE234 };
            }
            0x800DE234 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DE234); return;
            }
            0x800DE238 => {
                cyc += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[5] >> 31;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DE25C } else { 0x800DE258 };
            }
            0x800DE258 => {
                cyc += 1;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                cur_pc = 0x800DE25C;
            }
            0x800DE25C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DE29C } else { 0x800DE270 };
            }
            0x800DE270 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800DE2C0 } else { 0x800DE294 };
            }
            0x800DE294 => {
                cyc += 2;
                cur_pc = 0x800DE2C4;
            }
            0x800DE29C => {
                cyc += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DE2C4 } else { 0x800DE2C0 };
            }
            0x800DE2C0 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                cur_pc = 0x800DE2C4;
            }
            0x800DE2C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE31C } else { 0x800DE2D4 };
            }
            0x800DE2D4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DE320 } else { 0x800DE2E8 };
            }
            0x800DE2E8 => {
                cyc += 9;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DE320 } else { 0x800DE30C };
            }
            0x800DE30C => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                cur_pc = 0x800DE320;
            }
            0x800DE31C => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x800DE320;
            }
            0x800DE320 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE358; return; }
                cur_pc = 0x800DE330;
            }
            0x800DE330 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DE4B4 } else { 0x800DE340 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de340(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE340 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE368 } else { 0x800DE350 };
            }
            0x800DE350 => {
                cyc += 2;
                cur_pc = 0x800DE4B4;
            }
            0x800DE358 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE4B4 } else { 0x800DE368 };
            }
            0x800DE368 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE3C8 } else { 0x800DE378 };
            }
            0x800DE378 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE3B8 } else { 0x800DE388 };
            }
            0x800DE388 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE3B0 } else { 0x800DE3A0 };
            }
            0x800DE3A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800DE3CC } else { 0x800DE3B0 };
            }
            0x800DE3B0 => {
                cyc += 2;
                p.r[3] = 0x00000001;
                cur_pc = 0x800DE3C8;
            }
            0x800DE3B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17]) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE3C8;
            }
            0x800DE3C8 => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800DE3CC;
            }
            0x800DE3CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE4B4 } else { 0x800DE3D4 };
            }
            0x800DE3D4 => {
                cyc += 2;
                p.r[31] = 0x800DE3DC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DE3DC => {
                cyc += 16;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[17] = 0x66660000;
                p.r[17] = 0x66666667;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[16] = ((p.r[3] as i32) >> 1) as u32;
                p.r[31] = 0x800DE41C;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DE41C => {
                cyc += 29;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = p.lo;
                                                p.op_mult(p.r[16], p.r[3]);
                p.r[16] = p.lo;
                p.r[3] = 0x60600000;
                p.r[3] = 0x60606061;
                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.hi;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[4] = p.r[3].wrapping_sub(p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE4A0 } else { 0x800DE490 };
            }
            0x800DE490 => {
                cyc += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE4A4 } else { 0x800DE4A0 };
            }
            0x800DE4A0 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x800DE4A4;
            }
            0x800DE4A4 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800DE4B4;
            }
            0x800DE4B4 => {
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
            0x800DE4E8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800DE514 } else { 0x800DE500 };
            }
            0x800DE500 => {
                cyc += 5;
                p.r[16] = p.r[4].wrapping_add(0x0000009C);
                p.r[6] = p.r[4].wrapping_add(0x0000014C);
                p.r[3] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x000005A4);
                cur_pc = 0x800DE524;
            }
            0x800DE514 => {
                cyc += 4;
                p.r[16] = p.r[4].wrapping_add(0x0000006C);
                p.r[6] = p.r[4].wrapping_add(0x000004FC);
                p.r[3] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x000005E4);
                cur_pc = 0x800DE524;
            }
            0x800DE524 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE5DC; return; }
                cur_pc = 0x800DE534;
            }
            0x800DE534 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE55C; return; }
                cur_pc = 0x800DE544;
            }
            0x800DE544 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DE5DC } else { 0x800DE54C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de54c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE54C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE5DC } else { 0x800DE55C };
            }
            0x800DE55C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DE578 } else { 0x800DE574 };
            }
            0x800DE574 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DE578;
            }
            0x800DE578 => {
                cyc += 6;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x000000E4);
                cur_pc = if b_taken { 0x800DE5E0 } else { 0x800DE590 };
            }
            0x800DE590 => {
                cyc += 4;
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800DE5A0;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DE5A0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DE5AC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800DE5AC => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x0000012C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800DE5C0;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DE5C0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DE5CC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800DE5CC => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000018), p.r[2] as u8);
                cur_pc = 0x800DE5E0;
            }
            0x800DE5DC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000018), 0u32 as u8);
                cur_pc = 0x800DE5E0;
            }
            0x800DE5E0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DE5F8 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800DE638 } else { 0x800DE628 };
            }
            0x800DE628 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x800DE648 } else { 0x800DE638 };
            }
            0x800DE638 => {
                cyc += 2;
                p.r[31] = 0x800DE640;
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                p.cycles = cyc; p.pc = 0x800EC938; return;
            }
            0x800DE640 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DEC18; return;
            }
            0x800DE648 => {
                cyc += 3;
                p.r[16] = p.r[19];
                p.r[31] = 0x800DE654;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE654 => {
                cyc += 5;
                p.r[4] = 0x00000009;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000D4), p.r[2] as u8);
                p.r[31] = 0x800DE668;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE668 => {
                cyc += 5;
                p.r[4] = 0x00000031;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000D5), p.r[2] as u8);
                p.r[31] = 0x800DE67C;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE67C => {
                cyc += 5;
                p.r[4] = 0x00000039;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000D7), p.r[2] as u8);
                p.r[31] = 0x800DE690;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE690 => {
                cyc += 5;
                p.r[4] = 0x0000003A;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000D9), p.r[2] as u8);
                p.r[31] = 0x800DE6A4;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE6A4 => {
                cyc += 5;
                p.r[4] = 0x0000003B;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000DA), p.r[2] as u8);
                p.r[31] = 0x800DE6B8;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE6B8 => {
                cyc += 5;
                p.r[4] = 0x0000003C;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000DB), p.r[2] as u8);
                p.r[31] = 0x800DE6CC;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE6CC => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x000000E6), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x000000D8), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE6FC; return; }
                cur_pc = 0x800DE6E4;
            }
            0x800DE6E4 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x800DE6F0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de6f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE6F0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE6FC;
            }
            0x800DE6FC => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D7), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE728 } else { 0x800DE710 };
            }
            0x800DE710 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x800DE71C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE71C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE728;
            }
            0x800DE728 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D9), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE754 } else { 0x800DE73C };
            }
            0x800DE73C => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x800DE748;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE748 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE754;
            }
            0x800DE754 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000DA), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE780 } else { 0x800DE768 };
            }
            0x800DE768 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x800DE774;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE774 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE780;
            }
            0x800DE780 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000DB), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE7AC } else { 0x800DE794 };
            }
            0x800DE794 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x800DE7A0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE7A0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE7AC;
            }
            0x800DE7AC => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000E6), p.r[3] as u8);
                p.r[18] = 0x00000000;
                p.r[4] = 0x0000001D;
                p.r[31] = 0x800DE7C0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE7C0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000018;
                cur_pc = if b_taken { 0x800DE7F0 } else { 0x800DE7CC };
            }
            0x800DE7CC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[19];
                cur_pc = if b_taken { 0x800DE7F4 } else { 0x800DE7DC };
            }
            0x800DE7DC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[18] = p.r[2];
                p.r[4] = 0x00000018;
                cur_pc = 0x800DE7F0;
            }
            0x800DE7F0 => {
                cyc += 1;
                p.r[16] = p.r[19];
                cur_pc = 0x800DE7F4;
            }
            0x800DE7F4 => {
                cyc += 4;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000D3), p.r[18] as u8);
                p.r[31] = 0x800DE804;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE804 => {
                cyc += 5;
                p.r[4] = 0x0000001B;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000E1), p.r[2] as u8);
                p.r[31] = 0x800DE818;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE818 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000DE), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE84C } else { 0x800DE82C };
            }
            0x800DE82C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE84C } else { 0x800DE83C };
            }
            0x800DE83C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D5)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE84C;
            }
            0x800DE84C => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000DE), p.r[3] as u8);
                p.r[16] = 0x00000000;
                p.r[4] = 0x00000019;
                p.r[31] = 0x800DE860;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de860(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE860 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE8B0 } else { 0x800DE86C };
            }
            0x800DE86C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE88C } else { 0x800DE87C };
            }
            0x800DE87C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE8B0 } else { 0x800DE88C };
            }
            0x800DE88C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE8B4 } else { 0x800DE89C };
            }
            0x800DE89C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DE8B4 } else { 0x800DE8B0 };
            }
            0x800DE8B0 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x800DE8B4;
            }
            0x800DE8B4 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000E3), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800DE8F0 } else { 0x800DE8C8 };
            }
            0x800DE8C8 => {
                cyc += 3;
                p.r[4] = 0x0000001A;
                p.r[31] = 0x800DE8D4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE8D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE8F0 } else { 0x800DE8E0 };
            }
            0x800DE8E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DE8F4 } else { 0x800DE8F0 };
            }
            0x800DE8F0 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x800DE8F4;
            }
            0x800DE8F4 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000E4), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E4)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE928 } else { 0x800DE908 };
            }
            0x800DE908 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DE928 } else { 0x800DE918 };
            }
            0x800DE918 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D5)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE928;
            }
            0x800DE928 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000E4), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E4)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DE97C } else { 0x800DE93C };
            }
            0x800DE93C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000016;
                cur_pc = if b_taken { 0x800DE980 } else { 0x800DE94C };
            }
            0x800DE94C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AE)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[19];
                cur_pc = if b_taken { 0x800DE984 } else { 0x800DE95C };
            }
            0x800DE95C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x800DE988 } else { 0x800DE96C };
            }
            0x800DE96C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800DE97C;
            }
            0x800DE97C => {
                cyc += 1;
                p.r[4] = 0x00000016;
                cur_pc = 0x800DE980;
            }
            0x800DE980 => {
                cyc += 1;
                p.r[16] = p.r[19];
                cur_pc = 0x800DE984;
            }
            0x800DE984 => {
                cyc += 1;
                p.r[5] = p.r[16];
                cur_pc = 0x800DE988;
            }
            0x800DE988 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x000000E2), p.r[3] as u8);
                p.r[31] = 0x800DE994;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DE994 => {
                cyc += 5;
                p.r[4] = 0x00000017;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000E0), p.r[2] as u8);
                p.r[31] = 0x800DE9A8;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de9a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DE9A8 => {
                cyc += 8;
                p.w8(p.r[17].wrapping_add(0x000000DF), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = 0x00000000;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000200));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DE9CC } else { 0x800DE9C8 };
            }
            0x800DE9C8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DE9CC;
            }
            0x800DE9CC => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DE9E8 } else { 0x800DE9D8 };
            }
            0x800DE9D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E3)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = p.r[2];
                cur_pc = 0x800DE9E8;
            }
            0x800DE9E8 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D6), p.r[4] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800DEA28 } else { 0x800DE9FC };
            }
            0x800DE9FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DEA1C } else { 0x800DEA0C };
            }
            0x800DEA0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001C;
                cur_pc = if b_taken { 0x800DEA2C } else { 0x800DEA1C };
            }
            0x800DEA1C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x000000E3), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x000000E1), 0u32 as u8);
                p.r[16] = 0x00000000;
                cur_pc = 0x800DEA28;
            }
            0x800DEA28 => {
                cyc += 1;
                p.r[4] = 0x0000001C;
                cur_pc = 0x800DEA2C;
            }
            0x800DEA2C => {
                cyc += 3;
                p.r[18] = p.r[19];
                p.r[31] = 0x800DEA38;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEA38 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DEA54 } else { 0x800DEA44 };
            }
            0x800DEA44 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2];
                cur_pc = 0x800DEA54;
            }
            0x800DEA54 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D0), p.r[16] as u8);
                p.r[16] = 0x00000000;
                p.r[4] = 0x0000001C;
                p.r[31] = 0x800DEA68;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEA68 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DEA84 } else { 0x800DEA74 };
            }
            0x800DEA74 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2];
                cur_pc = 0x800DEA84;
            }
            0x800DEA84 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D1), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DEAA8 } else { 0x800DEA98 };
            }
            0x800DEA98 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DEAAC } else { 0x800DEAA8 };
            }
            0x800DEAA8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800DEAAC;
            }
            0x800DEAAC => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000D2), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800DEAD0 } else { 0x800DEAC0 };
            }
            0x800DEAC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DEAD4 } else { 0x800DEAD0 };
            }
            0x800DEAD0 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800DEAD4;
            }
            0x800DEAD4 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000A2), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B5)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000021;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEBB0; return; }
                cur_pc = 0x800DEAE8;
            }
            0x800DEAE8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEBA8; return; }
                cur_pc = 0x800DEB04;
            }
            0x800DEB04 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DEB48 } else { 0x800DEB20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800deb20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DEB20 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DEBA8 } else { 0x800DEB30 };
            }
            0x800DEB30 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DEBA8 } else { 0x800DEB40 };
            }
            0x800DEB40 => {
                cyc += 2;
                cur_pc = 0x800DEB98;
            }
            0x800DEB48 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DEB7C } else { 0x800DEB64 };
            }
            0x800DEB64 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DEBA8 } else { 0x800DEB74 };
            }
            0x800DEB74 => {
                cyc += 2;
                cur_pc = 0x800DEB98;
            }
            0x800DEB7C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000021;
                cur_pc = if b_taken { 0x800DEBB0 } else { 0x800DEB98 };
            }
            0x800DEB98 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DEBAC } else { 0x800DEBA8 };
            }
            0x800DEBA8 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000B5), p.r[2] as u8);
                cur_pc = 0x800DEBAC;
            }
            0x800DEBAC => {
                cyc += 1;
                p.r[4] = 0x00000021;
                cur_pc = 0x800DEBB0;
            }
            0x800DEBB0 => {
                cyc += 3;
                p.r[16] = p.r[19];
                p.r[31] = 0x800DEBBC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEBBC => {
                cyc += 5;
                p.r[4] = 0x00000020;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000E7), p.r[2] as u8);
                p.r[31] = 0x800DEBD0;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEBD0 => {
                cyc += 5;
                p.r[4] = 0x0000001F;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000E8), p.r[2] as u8);
                p.r[31] = 0x800DEBE4;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEBE4 => {
                cyc += 5;
                p.r[4] = 0x0000001E;
                p.r[5] = p.r[16];
                p.w8(p.r[17].wrapping_add(0x000000EA), p.r[2] as u8);
                p.r[31] = 0x800DEBF8;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEBF8 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.w8(p.r[17].wrapping_add(0x000000EB), p.r[2] as u8);
                p.r[31] = 0x800DEC08;
                p.cycles = cyc; p.pc = 0x800DECA8; return;
            }
            0x800DEC08 => {
                cyc += 3;
                p.r[4] = 0x0000001F;
                p.r[31] = 0x800DEC14;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEC14 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000EE), p.r[2] as u8);
                cur_pc = 0x800DEC18;
            }
            0x800DEC18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DEC60 } else { 0x800DEC28 };
            }
            0x800DEC28 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DEC60 } else { 0x800DEC3C };
            }
            0x800DEC3C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEC88; return; }
                cur_pc = 0x800DEC4C;
            }
            0x800DEC4C => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000B8), p.r[2] as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                cur_pc = 0x800DEC80;
            }
            0x800DEC60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEC88; return; }
                cur_pc = 0x800DEC70;
            }
            0x800DEC70 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x000000B8), 0u32 as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800DEC80;
            }
            0x800DEC80 => {
                cyc += 2;
                p.r[31] = 0x800DEC88;
                p.r[4] = p.r[4].wrapping_add(0x00000006);
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dec88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DEC88 => {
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
            0x800DECA8 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x000000F0)) as u32;
                p.r[18] = 0x00000000;
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[3] == 0u32;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800DEE44 } else { 0x800DECDC };
            }
            0x800DECDC => {
                cyc += 8;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.r[4] = 0x0000001A;
                p.r[17] = p.r[19];
                p.r[5] = p.r[17];
                p.w8(p.r[16].wrapping_add(0x000000F0), 0u32 as u8);
                p.r[2] = p.r[2] << 24;
                p.r[31] = 0x800DECFC;
                p.r[18] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DECFC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x800DED3C } else { 0x800DED08 };
            }
            0x800DED08 => {
                cyc += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DED3C;
            }
            0x800DED3C => {
                cyc += 3;
                p.r[4] = 0x0000001B;
                p.r[31] = 0x800DED48;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DED48 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x800DED88 } else { 0x800DED54 };
            }
            0x800DED54 => {
                cyc += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x00000002;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DED88;
            }
            0x800DED88 => {
                cyc += 3;
                p.r[4] = 0x00000017;
                p.r[31] = 0x800DED94;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DED94 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x800DEDD4 } else { 0x800DEDA0 };
            }
            0x800DEDA0 => {
                cyc += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x00000003;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DEDD4;
            }
            0x800DEDD4 => {
                cyc += 3;
                p.r[4] = 0x00000016;
                p.r[31] = 0x800DEDE0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEDE0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x800DEE20 } else { 0x800DEDEC };
            }
            0x800DEDEC => {
                cyc += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x00000004;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DEE20;
            }
            0x800DEE20 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DEE48 } else { 0x800DEE3C };
            }
            0x800DEE3C => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DEE44;
            }
            0x800DEE44 => {
                cyc += 1;
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                cur_pc = 0x800DEE48;
            }
            0x800DEE48 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001A;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF330; return; }
                cur_pc = 0x800DEE50;
            }
            0x800DEE50 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[2] = 0x21430000;
                p.r[2] = 0x21431122;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFDC; return; }
                cur_pc = 0x800DEE64;
            }
            0x800DEE64 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x42310000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEEBC; return; }
                cur_pc = 0x800DEE6C;
            }
            0x800DEE6C => {
                cyc += 3;
                p.r[2] = 0x12110000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFA8; return; }
                cur_pc = 0x800DEE78;
            }
            0x800DEE78 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x12230000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEE9C; return; }
                cur_pc = 0x800DEE80;
            }
            0x800DEE80 => {
                cyc += 3;
                p.r[2] = 0x11300000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x11400000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEF10; return; }
                cur_pc = 0x800DEE8C;
            }
            0x800DEE8C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000067;
                p.cycles = cyc; p.pc = if b_taken { 0x800DEFC0 } else { 0x800DEE94 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dee94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DEE94 => {
                cyc += 2;
                p.r[17] = p.r[19];
                p.cycles = cyc; p.pc = 0x800DF334; return;
            }
            0x800DEE9C => {
                cyc += 3;
                p.r[2] = p.r[2] | 0x3344;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x12340000;
                cur_pc = if b_taken { 0x800DEF30 } else { 0x800DEEA8 };
            }
            0x800DEEA8 => {
                cyc += 3;
                p.r[2] = p.r[2] | 0x4321;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0x00000021;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF0D0; return; }
                cur_pc = 0x800DEEB4;
            }
            0x800DEEB4 => {
                cyc += 2;
                p.r[4] = 0x0000001A;
                p.cycles = cyc; p.pc = 0x800DF330; return;
            }
            0x800DEEBC => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DEF18 } else { 0x800DEEC4 };
            }
            0x800DEEC4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x43100000;
                cur_pc = if b_taken { 0x800DEEE8 } else { 0x800DEECC };
            }
            0x800DEECC => {
                cyc += 3;
                p.r[2] = 0x34100000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x34200000;
                cur_pc = if b_taken { 0x800DEF00 } else { 0x800DEED8 };
            }
            0x800DEED8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DEF20 } else { 0x800DEEE0 };
            }
            0x800DEEE0 => {
                cyc += 2;
                p.r[4] = 0x0000001A;
                p.cycles = cyc; p.pc = 0x800DF330; return;
            }
            0x800DEEE8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x43200000;
                cur_pc = if b_taken { 0x800DEF08 } else { 0x800DEEF0 };
            }
            0x800DEEF0 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000065;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFC0; return; }
                cur_pc = 0x800DEEF8;
            }
            0x800DEEF8 => {
                cyc += 2;
                p.r[4] = 0x0000001A;
                p.cycles = cyc; p.pc = 0x800DF330; return;
            }
            0x800DEF00 => {
                cyc += 2;
                p.r[2] = 0x00000064;
                p.cycles = cyc; p.pc = 0x800DEFC0; return;
            }
            0x800DEF08 => {
                cyc += 2;
                p.r[2] = 0x00000066;
                p.cycles = cyc; p.pc = 0x800DEFC0; return;
            }
            0x800DEF10 => {
                cyc += 2;
                p.r[2] = 0x00000068;
                p.cycles = cyc; p.pc = 0x800DEFC0; return;
            }
            0x800DEF18 => {
                cyc += 2;
                p.r[2] = 0x00000069;
                p.cycles = cyc; p.pc = 0x800DEFC0; return;
            }
            0x800DEF20 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x000007CD), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x000000EA), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800DEFCC; return;
            }
            0x800DEF30 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000007D5)) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x0000001F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFCC; return; }
                cur_pc = 0x800DEF48;
            }
            0x800DEF48 => {
                cyc += 2;
                p.r[31] = 0x800DEF50;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEF50 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFCC; return; }
                cur_pc = 0x800DEF5C;
            }
            0x800DEF5C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000007D1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DEFCC; return; }
                cur_pc = 0x800DEF6C;
            }
            0x800DEF6C => {
                cyc += 8;
                p.w8(p.r[16].wrapping_add(0x000007D1), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007E0)) as u32;
                p.r[4] = 0x0000001F;
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x000007E0), p.r[2] as u16);
                p.r[31] = 0x800DEF8C;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DEF8C => {
                cyc += 5;
                p.r[4] = 0x00000018;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800DEFA0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DEFA0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DEFCC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800defa8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DEFA8 => {
                cyc += 3;
                p.r[4] = 0x0000001E;
                p.r[31] = 0x800DEFB4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DEFB4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000006A;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF32C; return; }
                cur_pc = 0x800DEFC0;
            }
            0x800DEFC0 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x000007D4), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x000000EC), p.r[2] as u8);
                cur_pc = 0x800DEFCC;
            }
            0x800DEFCC => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.r[4] = 0x0000001A;
                p.cycles = cyc; p.pc = 0x800DF330; return;
            }
            0x800DEFDC => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007D6)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DF034 } else { 0x800DF00C };
            }
            0x800DF00C => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007D6)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800DF038;
            }
            0x800DF034 => {
                cyc += 1;
                p.r[3] = 0x0000001E;
                cur_pc = 0x800DF038;
            }
            0x800DF038 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DF070 } else { 0x800DF064 };
            }
            0x800DF064 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F0));
                cur_pc = 0x800DF080;
            }
            0x800DF070 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DF080;
            }
            0x800DF080 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = 0x00000000;
                p.r[3] = p.r[16];
                cur_pc = 0x800DF08C;
            }
            0x800DF08C => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x000007D6), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x800DF08C } else { 0x800DF0A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800DF0A0 => {
                cyc += 7;
                p.r[4] = 0x00000021;
                p.r[5] = 0x00000000;
                p.w16(p.r[16].wrapping_add(0x000007EA), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.r[31] = 0x800DF0BC;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DF0BC => {
                cyc += 5;
                p.r[4] = 0x00000018;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800DF324; return;
            }
            0x800DF0D0 => {
                cyc += 3;
                p.r[17] = p.r[19];
                p.r[31] = 0x800DF0DC;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF0DC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF188; return; }
                cur_pc = 0x800DF0E8;
            }
            0x800DF0E8 => {
                cyc += 2;
                p.r[31] = 0x800DF0F0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF0F0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF18C; return; }
                cur_pc = 0x800DF0FC;
            }
            0x800DF0FC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF148; return; }
                cur_pc = 0x800DF10C;
            }
            0x800DF10C => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x000001F4), 0u32);
                p.r[4] = 0x0000001F;
                p.r[31] = 0x800DF11C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF11C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF18C; return; }
                cur_pc = 0x800DF128;
            }
            0x800DF128 => {
                cyc += 3;
                p.r[4] = 0x0000001E;
                p.r[31] = 0x800DF134;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF134 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF18C; return; }
                cur_pc = 0x800DF140;
            }
            0x800DF140 => {
                cyc += 2;
                p.r[4] = 0x00000019;
                p.cycles = cyc; p.pc = 0x800DF180; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df148(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF148 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x000001F4), p.r[2]);
                p.r[4] = 0x0000001F;
                p.r[31] = 0x800DF158;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF158 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001F;
                cur_pc = if b_taken { 0x800DF18C } else { 0x800DF164 };
            }
            0x800DF164 => {
                cyc += 3;
                p.r[4] = 0x0000001E;
                p.r[31] = 0x800DF170;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF170 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001F;
                cur_pc = if b_taken { 0x800DF18C } else { 0x800DF17C };
            }
            0x800DF17C => {
                cyc += 1;
                p.r[4] = 0x0000001D;
                cur_pc = 0x800DF180;
            }
            0x800DF180 => {
                cyc += 2;
                p.r[31] = 0x800DF188;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DF188 => {
                cyc += 1;
                p.r[4] = 0x0000001F;
                cur_pc = 0x800DF18C;
            }
            0x800DF18C => {
                cyc += 3;
                p.r[17] = p.r[19];
                p.r[31] = 0x800DF198;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF198 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001E;
                cur_pc = if b_taken { 0x800DF244 } else { 0x800DF1A4 };
            }
            0x800DF1A4 => {
                cyc += 2;
                p.r[31] = 0x800DF1AC;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF1AC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF248; return; }
                cur_pc = 0x800DF1B8;
            }
            0x800DF1B8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DF204 } else { 0x800DF1C8 };
            }
            0x800DF1C8 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x000007C8), 0u32);
                p.r[4] = 0x00000021;
                p.r[31] = 0x800DF1D8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF1D8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF248; return; }
                cur_pc = 0x800DF1E4;
            }
            0x800DF1E4 => {
                cyc += 3;
                p.r[4] = 0x00000020;
                p.r[31] = 0x800DF1F0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF1F0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF248; return; }
                cur_pc = 0x800DF1FC;
            }
            0x800DF1FC => {
                cyc += 2;
                cur_pc = 0x800DF23C;
            }
            0x800DF204 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x000007C8), p.r[2]);
                p.r[4] = 0x00000021;
                p.r[31] = 0x800DF214;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF214 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF248; return; }
                cur_pc = 0x800DF220;
            }
            0x800DF220 => {
                cyc += 3;
                p.r[4] = 0x00000020;
                p.r[31] = 0x800DF22C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF22C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF248; return; }
                cur_pc = 0x800DF238;
            }
            0x800DF238 => {
                cyc += 1;
                p.r[4] = 0x0000001A;
                cur_pc = 0x800DF23C;
            }
            0x800DF23C => {
                cyc += 2;
                p.r[31] = 0x800DF244;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DF244 => {
                cyc += 1;
                p.r[4] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x800DF248; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df248(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF248 => {
                cyc += 3;
                p.r[17] = p.r[19];
                p.r[31] = 0x800DF254;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF254 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001F;
                cur_pc = if b_taken { 0x800DF288 } else { 0x800DF260 };
            }
            0x800DF260 => {
                cyc += 2;
                p.r[31] = 0x800DF268;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF268 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000021;
                cur_pc = if b_taken { 0x800DF28C } else { 0x800DF274 };
            }
            0x800DF274 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x000007D0), p.r[2] as u8);
                p.r[4] = 0x00000018;
                p.r[31] = 0x800DF288;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DF288 => {
                cyc += 1;
                p.r[4] = 0x00000021;
                cur_pc = 0x800DF28C;
            }
            0x800DF28C => {
                cyc += 3;
                p.r[17] = p.r[19];
                p.r[31] = 0x800DF298;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF298 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000020;
                cur_pc = if b_taken { 0x800DF30C } else { 0x800DF2A4 };
            }
            0x800DF2A4 => {
                cyc += 2;
                p.r[31] = 0x800DF2AC;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF2AC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001F;
                cur_pc = if b_taken { 0x800DF30C } else { 0x800DF2B8 };
            }
            0x800DF2B8 => {
                cyc += 2;
                p.r[31] = 0x800DF2C0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF2C0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000001E;
                cur_pc = if b_taken { 0x800DF30C } else { 0x800DF2CC };
            }
            0x800DF2CC => {
                cyc += 2;
                p.r[31] = 0x800DF2D4;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF2D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF30C } else { 0x800DF2E0 };
            }
            0x800DF2E0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001B;
                cur_pc = if b_taken { 0x800DF304 } else { 0x800DF2F0 };
            }
            0x800DF2F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF304 } else { 0x800DF300 };
            }
            0x800DF300 => {
                cyc += 1;
                p.r[4] = 0x00000017;
                cur_pc = 0x800DF304;
            }
            0x800DF304 => {
                cyc += 2;
                p.r[31] = 0x800DF30C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DF30C => {
                cyc += 6;
                p.r[4] = 0x00000018;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000063;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                cur_pc = 0x800DF324;
            }
            0x800DF324 => {
                cyc += 2;
                p.r[31] = 0x800DF32C;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DF32C => {
                cyc += 1;
                p.r[4] = 0x0000001A;
                cur_pc = 0x800DF330;
            }
            0x800DF330 => {
                cyc += 1;
                p.r[17] = p.r[19];
                cur_pc = 0x800DF334;
            }
            0x800DF334 => {
                cyc += 2;
                p.r[31] = 0x800DF33C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF33C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000001B;
                p.cycles = cyc; p.pc = if b_taken { 0x800DF388 } else { 0x800DF348 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df348(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF348 => {
                cyc += 2;
                p.r[31] = 0x800DF350;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF350 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000016;
                cur_pc = if b_taken { 0x800DF388 } else { 0x800DF35C };
            }
            0x800DF35C => {
                cyc += 2;
                p.r[31] = 0x800DF364;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF364 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000017;
                cur_pc = if b_taken { 0x800DF388 } else { 0x800DF370 };
            }
            0x800DF370 => {
                cyc += 2;
                p.r[31] = 0x800DF378;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x800DF378 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DF388 } else { 0x800DF384 };
            }
            0x800DF384 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x000000F0), p.r[2] as u8);
                cur_pc = 0x800DF388;
            }
            0x800DF388 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF3CC } else { 0x800DF398 };
            }
            0x800DF398 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F2)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x000000F2), p.r[3] as u8);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DF3CC } else { 0x800DF3BC };
            }
            0x800DF3BC => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.w8(p.r[16].wrapping_add(0x000007CD), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                cur_pc = 0x800DF3CC;
            }
            0x800DF3CC => {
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
            0x800DF3EC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800DF410 } else { 0x800DF404 };
            }
            0x800DF404 => {
                cyc += 3;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x00000114);
                cur_pc = 0x800DF418;
            }
            0x800DF410 => {
                cyc += 2;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x0000009C);
                cur_pc = 0x800DF418;
            }
            0x800DF418 => {
                cyc += 35;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800DF4A4;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800DF4A4 => {
                cyc += 2;
                p.r[31] = 0x800DF4AC;
                p.r[4] = p.r[16].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x8015686C; return;
            }
            0x800DF4AC => {
                cyc += 2;
                p.r[31] = 0x800DF4B4;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = 0x8015686C; return;
            }
            0x800DF4B4 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000090);
                p.r[31] = 0x800DF4E0;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DF4E0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000050);
                p.r[31] = 0x800DF50C;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DF50C => {
                cyc += 28;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000070);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800DF57C;
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DF57C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF594 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                cur_pc = if b_taken { 0x800DF5BC } else { 0x800DF5B0 };
            }
            0x800DF5B0 => {
                cyc += 3;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000014C);
                p.cycles = cyc; p.pc = 0x800DF5C4; return;
            }
            0x800DF5BC => {
                cyc += 2;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x000004FC);
                p.cycles = cyc; p.pc = 0x800DF5C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df5c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF5C4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF5E0 } else { 0x800DF5DC };
            }
            0x800DF5DC => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800DF5E0;
            }
            0x800DF5E0 => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF604 } else { 0x800DF600 };
            }
            0x800DF600 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800DF604;
            }
            0x800DF604 => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x00000090);
                cur_pc = if b_taken { 0x800DF628 } else { 0x800DF624 };
            }
            0x800DF624 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800DF628;
            }
            0x800DF628 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800DF63C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800DF63C => {
                cyc += 15;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000024), p.r[2]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[4] = p.r[29].wrapping_add(0x00000030);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF67C } else { 0x800DF678 };
            }
            0x800DF678 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DF67C;
            }
            0x800DF67C => {
                cyc += 8;
                p.r[3] = p.r[3] << 16;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[31] = 0x800DF69C;
                p.r[16] = p.r[2].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800DF69C => {
                cyc += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[5] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[5]);
                cur_pc = if b_taken { 0x800DF6FC } else { 0x800DF6B0 };
            }
            0x800DF6B0 => {
                cyc += 3;
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF6C0 } else { 0x800DF6BC };
            }
            0x800DF6BC => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                cur_pc = 0x800DF6C0;
            }
            0x800DF6C0 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = ((p.r[4] as i32) >> 10) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800DF6F0 } else { 0x800DF6EC };
            }
            0x800DF6EC => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                cur_pc = 0x800DF6F0;
            }
            0x800DF6F0 => {
                cyc += 3;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800DF740;
            }
            0x800DF6FC => {
                cyc += 5;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFC00);
                p.op_mult(p.r[16], p.r[3]);
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                cur_pc = if b_taken { 0x800DF714 } else { 0x800DF710 };
            }
            0x800DF710 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                cur_pc = 0x800DF714;
            }
            0x800DF714 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[4] as i32) >> 10) as u32;
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800DF73C } else { 0x800DF738 };
            }
            0x800DF738 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x000003FF);
                cur_pc = 0x800DF73C;
            }
            0x800DF73C => {
                cyc += 1;
                p.r[2] = ((p.r[3] as i32) >> 10) as u32;
                cur_pc = 0x800DF740;
            }
            0x800DF740 => {
                cyc += 12;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF770 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000009D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF7C8; return; }
                cur_pc = 0x800DF788;
            }
            0x800DF788 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000239)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DF7B8 } else { 0x800DF798 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df798(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF798 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000B5)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DF7B8 } else { 0x800DF7A8 };
            }
            0x800DF7A8 => {
                cyc += 2;
                p.r[31] = 0x800DF7B0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DF7E0; return;
            }
            0x800DF7B0 => {
                cyc += 2;
                cur_pc = 0x800DF7D0;
            }
            0x800DF7B8 => {
                cyc += 2;
                p.r[31] = 0x800DF7C0;
                p.cycles = cyc; p.pc = 0x800DFD14; return;
            }
            0x800DF7C0 => {
                cyc += 2;
                cur_pc = 0x800DF7D0;
            }
            0x800DF7C8 => {
                cyc += 2;
                p.r[31] = 0x800DF7D0;
                p.cycles = cyc; p.pc = 0x800DF8A0; return;
            }
            0x800DF7D0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF7E0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x800DF800 } else { 0x800DF7F0 };
            }
            0x800DF7F0 => {
                cyc += 4;
                p.r[5] = p.r[4].wrapping_add(0x0000009C);
                p.r[6] = p.r[4].wrapping_add(0x000006DC);
                p.r[4] = p.r[4].wrapping_add(0x0000014C);
                cur_pc = 0x800DF80C;
            }
            0x800DF800 => {
                cyc += 3;
                p.r[5] = p.r[4].wrapping_add(0x0000006C);
                p.r[6] = p.r[4].wrapping_add(0x0000071C);
                p.r[4] = p.r[4].wrapping_add(0x000004FC);
                cur_pc = 0x800DF80C;
            }
            0x800DF80C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF828 } else { 0x800DF824 };
            }
            0x800DF824 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DF828;
            }
            0x800DF828 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF83C } else { 0x800DF834 };
            }
            0x800DF834 => {
                cyc += 2;
                p.r[31] = 0x800DF83C;
                p.r[4] = p.r[6];
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800DF83C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF84C => {
                cyc += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0x0000009C);
                cur_pc = if b_taken { 0x800DF860 } else { 0x800DF858 };
            }
            0x800DF858 => {
                cyc += 2;
                p.r[4] = p.r[4].wrapping_add(0x000006DC);
                cur_pc = 0x800DF868;
            }
            0x800DF860 => {
                cyc += 2;
                p.r[2] = p.r[4].wrapping_add(0x0000006C);
                p.r[4] = p.r[4].wrapping_add(0x0000071C);
                cur_pc = 0x800DF868;
            }
            0x800DF868 => {
                cyc += 14;
                p.w8(p.r[2].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000014), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF8A0 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF8E8 } else { 0x800DF8C0 };
            }
            0x800DF8C0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006E6)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000020C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF8DC } else { 0x800DF8D8 };
            }
            0x800DF8D8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DF8DC;
            }
            0x800DF8DC => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DF964; return; }
                cur_pc = 0x800DF8E8;
            }
            0x800DF8E8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006E6)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000020C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800DF904 } else { 0x800DF900 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df900(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DF900 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DF904;
            }
            0x800DF904 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DF940 } else { 0x800DF910 };
            }
            0x800DF910 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006F0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001B2)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DF92C } else { 0x800DF928 };
            }
            0x800DF928 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DF92C;
            }
            0x800DF92C => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DF964 } else { 0x800DF940 };
            }
            0x800DF940 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DF964 } else { 0x800DF950 };
            }
            0x800DF950 => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.r[31] = 0x800DF95C;
                p.r[5] = p.r[16].wrapping_add(0x0000009C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800DF95C => {
                cyc += 2;
                p.r[4] = p.r[16];
                cur_pc = 0x800DF974;
            }
            0x800DF964 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000009D), p.r[2] as u8);
                p.r[31] = 0x800DF970;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800DF970 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800DF974;
            }
            0x800DF974 => {
                cyc += 2;
                p.r[31] = 0x800DF97C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DFB28; return;
            }
            0x800DF97C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DF990 => {
                cyc += 7;
                p.r[2] = 0x00000001;
                p.w8(p.r[5].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000019), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DF9B8 } else { 0x800DF9AC };
            }
            0x800DF9AC => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                cur_pc = 0x800DFA18;
            }
            0x800DF9B8 => {
                cyc += 24;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                cur_pc = 0x800DFA18;
            }
            0x800DFA18 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DFA20 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800DFA50 } else { 0x800DFA3C };
            }
            0x800DFA3C => {
                cyc += 5;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000009C);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x0000009D)) as u32;
                cur_pc = 0x800DFA5C;
            }
            0x800DFA50 => {
                cyc += 3;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x0000006C);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00000452)) as u32;
                cur_pc = 0x800DFA5C;
            }
            0x800DFA5C => {
                cyc += 3;
                                let b_taken = p.r[4] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFB08; return; }
                cur_pc = 0x800DFA68;
            }
            0x800DFA68 => {
                cyc += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DFA7C;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DFA7C => {
                cyc += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFB08; return; }
                cur_pc = 0x800DFAC4;
            }
            0x800DFAC4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DFADC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800DFADC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800DFAF0 } else { 0x800DFAEC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfaec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DFAEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFAF0;
            }
            0x800DFAF0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DFB08 } else { 0x800DFAFC };
            }
            0x800DFAFC => {
                cyc += 3;
                p.w8(p.r[18].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x800DFB0C;
            }
            0x800DFB08 => {
                cyc += 1;
                p.w8(p.r[18].wrapping_add(0x00000002), 0u32 as u8);
                cur_pc = 0x800DFB0C;
            }
            0x800DFB0C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DFB28 => {
                cyc += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x800DFB78 } else { 0x800DFB34 };
            }
            0x800DFB34 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000D0)) as u32;
                p.r[7] = p.r[4].wrapping_add(0x0000014C);
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0x000006DC);
                cur_pc = if b_taken { 0x800DFB54 } else { 0x800DFB44 };
            }
            0x800DFB44 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000D1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DFB64 } else { 0x800DFB54 };
            }
            0x800DFB54 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x000001B0)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001BA)) as u32;
                p.r[3] = p.r[3] << 16;
                cur_pc = 0x800DFBA4;
            }
            0x800DFB64 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001B0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DFBD0;
            }
            0x800DFB78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000044)) as u32;
                p.r[7] = p.r[4].wrapping_add(0x000004FC);
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800DFB98 } else { 0x800DFB88 };
            }
            0x800DFB88 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000045)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DFBC0 } else { 0x800DFB98 };
            }
            0x800DFB98 => {
                cyc += 3;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000560)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000056A)) as u32;
                p.r[3] = p.r[3] << 16;
                cur_pc = 0x800DFBA4;
            }
            0x800DFBA4 => {
                cyc += 7;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.lo;
                cur_pc = 0x800DFBD0;
            }
            0x800DFBC0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000560)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 15) as u32;
                cur_pc = 0x800DFBD0;
            }
            0x800DFBD0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DFBF8 } else { 0x800DFBEC };
            }
            0x800DFBEC => {
                cyc += 3;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B8));
                cur_pc = 0x800DFC08;
            }
            0x800DFBF8 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[6] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DFC08;
            }
            0x800DFC08 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFC24 } else { 0x800DFC20 };
            }
            0x800DFC20 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFC24;
            }
            0x800DFC24 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFD0C; return; }
                cur_pc = 0x800DFC30;
            }
            0x800DFC30 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFC58 } else { 0x800DFC54 };
            }
            0x800DFC54 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFC58;
            }
            0x800DFC58 => {
                cyc += 7;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DFC78 } else { 0x800DFC74 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfc74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DFC74 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DFC74); return;
            }
            0x800DFC78 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DFC90 } else { 0x800DFC84 };
            }
            0x800DFC84 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DFC90 } else { 0x800DFC8C };
            }
            0x800DFC8C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DFC8C); return;
            }
            0x800DFC90 => {
                cyc += 7;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[5]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFCB0 } else { 0x800DFCAC };
            }
            0x800DFCAC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFCB0;
            }
            0x800DFCB0 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DFD0C } else { 0x800DFCC0 };
            }
            0x800DFCC0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DFCE4 } else { 0x800DFCD4 };
            }
            0x800DFCD4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000CC));
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DFD08;
            }
            0x800DFCE4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFD0C } else { 0x800DFCF8 };
            }
            0x800DFCF8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000CC));
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800DFD08;
            }
            0x800DFD08 => {
                cyc += 1;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800DFD0C;
            }
            0x800DFD0C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DFD14 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000005BD)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000001;
                cur_pc = if b_taken { 0x800DFD50 } else { 0x800DFD38 };
            }
            0x800DFD38 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000605)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DFD60 } else { 0x800DFD48 };
            }
            0x800DFD48 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                cur_pc = 0x800DFD78;
            }
            0x800DFD50 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000605)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800DFD7C } else { 0x800DFD60 };
            }
            0x800DFD60 => {
                cyc += 2;
                p.r[31] = 0x800DFD68;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800DFD68 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800DFD7C } else { 0x800DFD74 };
            }
            0x800DFD74 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x800DFD78;
            }
            0x800DFD78 => {
                cyc += 1;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800DFD7C;
            }
            0x800DFD7C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFDD8; return; }
                cur_pc = 0x800DFD84;
            }
            0x800DFD84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFDA0; return; }
                cur_pc = 0x800DFD94;
            }
            0x800DFD94 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000009D), p.r[2] as u8);
                p.r[31] = 0x800DFDA0;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfda0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DFDA0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DFDC0 } else { 0x800DFDB0 };
            }
            0x800DFDB0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000A7)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800DFDD0 } else { 0x800DFDC0 };
            }
            0x800DFDC0 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DFDCC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DFDFC; return;
            }
            0x800DFDCC => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800DFDD0;
            }
            0x800DFDD0 => {
                cyc += 2;
                p.r[31] = 0x800DFDD8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E0208; return;
            }
            0x800DFDD8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DFDF0 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DFDFC => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5];
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800DFE44 } else { 0x800DFE2C };
            }
            0x800DFE2C => {
                cyc += 6;
                p.r[20] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[19] = p.r[4].wrapping_add(0x0000009C);
                p.r[18] = p.r[4].wrapping_add(0x000000D0);
                p.r[21] = p.r[4].wrapping_add(0x00000234);
                cur_pc = 0x800DFE58;
            }
            0x800DFE44 => {
                cyc += 5;
                p.r[20] = p.r[4].wrapping_add(0x000004FC);
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[19] = p.r[4].wrapping_add(0x0000006C);
                p.r[18] = p.r[4].wrapping_add(0x00000044);
                p.r[21] = p.r[4].wrapping_add(0x000000D8);
                cur_pc = 0x800DFE58;
            }
            0x800DFE58 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFE74 } else { 0x800DFE70 };
            }
            0x800DFE70 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFE74;
            }
            0x800DFE74 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E01D4; return; }
                cur_pc = 0x800DFE80;
            }
            0x800DFE80 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DFE98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800DFE98 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFEAC } else { 0x800DFEA8 };
            }
            0x800DFEA8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFEAC;
            }
            0x800DFEAC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1423 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DFF14 } else { 0x800DFEB8 };
            }
            0x800DFEB8 => {
                cyc += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DFECC;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DFECC => {
                cyc += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E01DC; return; }
                cur_pc = 0x800DFF14;
            }
            0x800DFF14 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DFF4C } else { 0x800DFF24 };
            }
            0x800DFF24 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFF98; return; }
                cur_pc = 0x800DFF34;
            }
            0x800DFF34 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DFF88; return; }
                cur_pc = 0x800DFF44;
            }
            0x800DFF44 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DFF5C; return;
            }
            0x800DFF4C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DFF78 } else { 0x800DFF5C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dff5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DFF5C => {
                cyc += 2;
                p.r[31] = 0x800DFF64;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DFF64 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800DFF98;
            }
            0x800DFF78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800DFF98 } else { 0x800DFF88 };
            }
            0x800DFF88 => {
                cyc += 2;
                p.r[31] = 0x800DFF90;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DFF90 => {
                cyc += 2;
                p.r[2] = p.r[2] << 16;
                p.r[16] = ((p.r[2] as i32) >> 15) as u32;
                cur_pc = 0x800DFF98;
            }
            0x800DFF98 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E002C; return; }
                cur_pc = 0x800DFFA0;
            }
            0x800DFFA0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFFBC } else { 0x800DFFB8 };
            }
            0x800DFFB8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFFBC;
            }
            0x800DFFBC => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0048; return; }
                cur_pc = 0x800DFFC8;
            }
            0x800DFFC8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DFFE4 } else { 0x800DFFE0 };
            }
            0x800DFFE0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DFFE4;
            }
            0x800DFFE4 => {
                cyc += 6;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0010; return; }
                cur_pc = 0x800DFFFC;
            }
            0x800DFFFC => {
                cyc += 2;
                p.r[31] = 0x800E0004;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

