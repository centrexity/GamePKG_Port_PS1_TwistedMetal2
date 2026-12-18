// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E5080 {
        if v_pc < 0x800E4954 {
            if v_pc >= 0x800E4024 && v_pc <= 0x800E4264 { f_800e4024(p); return; }
            if v_pc >= 0x800E4270 && v_pc <= 0x800E4470 { f_800e4270(p); return; }
            if v_pc >= 0x800E4478 && v_pc <= 0x800E45A4 { f_800e4478(p); return; }
            if v_pc >= 0x800E45AC && v_pc <= 0x800E4738 { f_800e45ac(p); return; }
            if v_pc >= 0x800E4754 && v_pc <= 0x800E4934 { f_800e4754(p); return; }
        } else {
            if v_pc >= 0x800E4954 && v_pc <= 0x800E4A80 { f_800e4954(p); return; }
            if v_pc >= 0x800E4AC8 && v_pc <= 0x800E4C5C { f_800e4ac8(p); return; }
            if v_pc >= 0x800E4C74 && v_pc <= 0x800E4DC8 { f_800e4c74(p); return; }
            if v_pc >= 0x800E4DE4 && v_pc <= 0x800E4EFC { f_800e4de4(p); return; }
            if v_pc >= 0x800E4F0C && v_pc <= 0x800E5058 { f_800e4f0c(p); return; }
        }
    } else {
        if v_pc < 0x800E5890 {
            if v_pc >= 0x800E5080 && v_pc <= 0x800E5220 { f_800e5080(p); return; }
            if v_pc >= 0x800E5224 && v_pc <= 0x800E5358 { f_800e5224(p); return; }
            if v_pc >= 0x800E5360 && v_pc <= 0x800E54E4 { f_800e5360(p); return; }
            if v_pc >= 0x800E54E8 && v_pc <= 0x800E56E4 { f_800e54e8(p); return; }
            if v_pc >= 0x800E56E8 && v_pc <= 0x800E5878 { f_800e56e8(p); return; }
        } else {
            if v_pc >= 0x800E5890 && v_pc <= 0x800E5A08 { f_800e5890(p); return; }
            if v_pc >= 0x800E5A10 && v_pc <= 0x800E5B3C { f_800e5a10(p); return; }
            if v_pc >= 0x800E5B4C && v_pc <= 0x800E5C88 { f_800e5b4c(p); return; }
            if v_pc >= 0x800E5C98 && v_pc <= 0x800E5E1C { f_800e5c98(p); return; }
            if v_pc >= 0x800E5E24 && v_pc <= 0x800E5FFC { f_800e5e24(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800e4024(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4024 => {
                cyc += 2;
                p.r[31] = 0x800E402C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111314; return;
            }
            0x800E402C => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E405C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.r[22] = p.r[5];
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                cur_pc = if b_taken { 0x800E40AC } else { 0x800E4090 };
            }
            0x800E4090 => {
                cyc += 7;
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[21] = p.r[4].wrapping_add(0x0000009C);
                p.r[23] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x00000234);
                p.r[20] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000005A4);
                cur_pc = 0x800E40C4;
            }
            0x800E40AC => {
                cyc += 6;
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[21] = p.r[4].wrapping_add(0x0000006C);
                p.r[17] = p.r[4].wrapping_add(0x000000D8);
                p.r[23] = p.r[4].wrapping_add(0x000004FC);
                p.r[20] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000005E4);
                cur_pc = 0x800E40C4;
            }
            0x800E40C4 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E4690; return; }
                cur_pc = 0x800E40D4;
            }
            0x800E40D4 => {
                cyc += 2;
                p.r[31] = 0x800E40DC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E40DC => {
                cyc += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = 0x51EB851F;
                p.op_mult(p.r[4], p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[16] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E416C } else { 0x800E4124 };
            }
            0x800E4124 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4160 } else { 0x800E4134 };
            }
            0x800E4134 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4164 } else { 0x800E4144 };
            }
            0x800E4144 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4164 } else { 0x800E4160 };
            }
            0x800E4160 => {
                cyc += 1;
                p.r[16] = 0x00000002;
                cur_pc = 0x800E4164;
            }
            0x800E4164 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800E4434; return; }
                cur_pc = 0x800E416C;
            }
            0x800E416C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17].wrapping_add(0x00000364);
                cur_pc = if b_taken { 0x800E4198 } else { 0x800E417C };
            }
            0x800E417C => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[5] = p.r[20] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E4194;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011EB78; return;
            }
            0x800E4194 => {
                cyc += 1;
                p.r[3] = p.r[2];
                cur_pc = 0x800E4198;
            }
            0x800E4198 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[3]);
                                p.op_mult(p.r[16], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x800E41B8 } else { 0x800E41B0 };
            }
            0x800E41B0 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = 0x800E41B8;
            }
            0x800E41B8 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[4]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.op_mult(p.r[16], p.r[2]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E41D8 } else { 0x800E41D4 };
            }
            0x800E41D4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800E41D8;
            }
            0x800E41D8 => {
                cyc += 11;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E4204;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E4204 => {
                cyc += 20;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x800E4264 } else { 0x800E4254 };
            }
            0x800E4254 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[16] = p.r[3];
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800E427C; return;
            }
            0x800E4264 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E4280 } else { 0x800E4270 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4270(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4270 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[16] = p.r[3];
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                cur_pc = 0x800E427C;
            }
            0x800E427C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E4280;
            }
            0x800E4280 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x800E42A4 } else { 0x800E4294 };
            }
            0x800E4294 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[16] = p.r[3];
                p.r[2] = p.r[16].wrapping_sub(p.r[2]);
                cur_pc = 0x800E42BC;
            }
            0x800E42A4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E42C0 } else { 0x800E42B0 };
            }
            0x800E42B0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[16] = p.r[3];
                p.r[2] = p.r[5].wrapping_sub(p.r[2]);
                cur_pc = 0x800E42BC;
            }
            0x800E42BC => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x800E42C0;
            }
            0x800E42C0 => {
                cyc += 16;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800E4300;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E4300 => {
                cyc += 17;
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
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x800E4384 } else { 0x800E4344 };
            }
            0x800E4344 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[21].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800E4354;
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800E4354 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E4368 } else { 0x800E4364 };
            }
            0x800E4364 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x800E4368;
            }
            0x800E4368 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800E4378;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E4378 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[2]);
                cur_pc = 0x800E4398;
            }
            0x800E4384 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4398 } else { 0x800E4394 };
            }
            0x800E4394 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                cur_pc = 0x800E4398;
            }
            0x800E4398 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[16] >> 31;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E43CC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x800E43CC => {
                cyc += 5;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800E4434 } else { 0x800E43E0 };
            }
            0x800E43E0 => {
                cyc += 21;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = 0x800E4434;
            }
            0x800E4434 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E447C; return; }
                cur_pc = 0x800E443C;
            }
            0x800E443C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E447C; return; }
                cur_pc = 0x800E444C;
            }
            0x800E444C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 120 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E4478; return; }
                cur_pc = 0x800E4468;
            }
            0x800E4468 => {
                cyc += 2;
                p.r[31] = 0x800E4470;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E4D54; return;
            }
            0x800E4470 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E447C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4478(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4478 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000014), 0u32 as u16);
                cur_pc = 0x800E447C;
            }
            0x800E447C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E44A0 } else { 0x800E448C };
            }
            0x800E448C => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[16] = 0x00000001;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x00000050;
                cur_pc = 0x800E458C;
            }
            0x800E44A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E45A4 } else { 0x800E44B0 };
            }
            0x800E44B0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E44C8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E44C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000001;
                cur_pc = if b_taken { 0x800E4520 } else { 0x800E44D8 };
            }
            0x800E44D8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E44EC } else { 0x800E44E8 };
            }
            0x800E44E8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E44EC;
            }
            0x800E44EC => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 1650 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1252 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E4580 } else { 0x800E44F8 };
            }
            0x800E44F8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4510 } else { 0x800E4500 };
            }
            0x800E4500 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x0000005F;
                cur_pc = 0x800E458C;
            }
            0x800E4510 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x0000005A;
                cur_pc = 0x800E458C;
            }
            0x800E4520 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E4534 } else { 0x800E4530 };
            }
            0x800E4530 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E4534;
            }
            0x800E4534 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 341 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 568 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E4550 } else { 0x800E4540 };
            }
            0x800E4540 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x00000050;
                cur_pc = 0x800E458C;
            }
            0x800E4550 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 910 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E4568 } else { 0x800E4558 };
            }
            0x800E4558 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x0000005A;
                cur_pc = 0x800E458C;
            }
            0x800E4568 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4580 } else { 0x800E4570 };
            }
            0x800E4570 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x0000005F;
                cur_pc = 0x800E458C;
            }
            0x800E4580 => {
                cyc += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0x00000062;
                cur_pc = 0x800E458C;
            }
            0x800E458C => {
                cyc += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E4598;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800E4598 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x800E45AC; return;
            }
            0x800E45A4 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E45AC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e45ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E45AC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4650 } else { 0x800E45B4 };
            }
            0x800E45B4 => {
                cyc += 2;
                p.r[31] = 0x800E45BC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E45BC => {
                cyc += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E4688 } else { 0x800E45E0 };
            }
            0x800E45E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4690 } else { 0x800E45F0 };
            }
            0x800E45F0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4690 } else { 0x800E4600 };
            }
            0x800E4600 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E461C } else { 0x800E4618 };
            }
            0x800E4618 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E461C;
            }
            0x800E461C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4688 } else { 0x800E4628 };
            }
            0x800E4628 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E4648 } else { 0x800E4644 };
            }
            0x800E4644 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E4648;
            }
            0x800E4648 => {
                cyc += 2;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                cur_pc = 0x800E4680;
            }
            0x800E4650 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4690 } else { 0x800E466C };
            }
            0x800E466C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                cur_pc = 0x800E4680;
            }
            0x800E4680 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4690 } else { 0x800E4688 };
            }
            0x800E4688 => {
                cyc += 2;
                p.r[31] = 0x800E4690;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E4D54; return;
            }
            0x800E4690 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 32001 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E46C4 } else { 0x800E46AC };
            }
            0x800E46AC => {
                cyc += 2;
                p.r[31] = 0x800E46B4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E46B4 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800E46C4;
            }
            0x800E46C4 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E46F4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800E4714 } else { 0x800E4708 };
            }
            0x800E4708 => {
                cyc += 3;
                p.r[2] = p.r[4].wrapping_add(0x000006DC);
                p.r[16] = p.r[4].wrapping_add(0x00000234);
                cur_pc = 0x800E471C;
            }
            0x800E4714 => {
                cyc += 2;
                p.r[2] = p.r[4].wrapping_add(0x0000071C);
                p.r[16] = p.r[4].wrapping_add(0x000000D8);
                cur_pc = 0x800E471C;
            }
            0x800E471C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000035C)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000008);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[31] = 0x800E4738;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E4738 => {
                cyc += 7;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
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

pub fn f_800e4754(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4754 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[6] as u8);
                cur_pc = if b_taken { 0x800E47B4 } else { 0x800E479C };
            }
            0x800E479C => {
                cyc += 6;
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                p.r[17] = p.r[16].wrapping_add(0x0000009C);
                p.r[30] = p.r[16].wrapping_add(0x0000014C);
                p.r[19] = p.r[16].wrapping_add(0x00000234);
                p.r[21] = p.r[16].wrapping_add(0x000000D0);
                cur_pc = 0x800E47D0;
            }
            0x800E47B4 => {
                cyc += 7;
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                p.r[17] = p.r[16].wrapping_add(0x0000006C);
                p.r[19] = p.r[16].wrapping_add(0x000000D8);
                p.r[30] = p.r[16].wrapping_add(0x000004FC);
                p.r[21] = p.r[16].wrapping_add(0x00000044);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000453), p.r[2] as u8);
                cur_pc = 0x800E47D0;
            }
            0x800E47D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[18].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E47E8;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E47E8 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[8] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[8] as u8);
                p.r[31] = 0x800E47FC;
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800E47FC => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[16] = p.r[23] & 0xFF;
                p.r[5] = p.r[16];
                p.r[31] = 0x800E4810;
                p.r[6] = p.r[20];
                p.cycles = cyc; p.pc = 0x800E4CBC; return;
            }
            0x800E4810 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x800E48AC } else { 0x800E4818 };
            }
            0x800E4818 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E48AC } else { 0x800E4828 };
            }
            0x800E4828 => {
                cyc += 5;
                p.r[16] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E483C;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E483C => {
                cyc += 20;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E48AC } else { 0x800E488C };
            }
            0x800E488C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800E489C } else { 0x800E4894 };
            }
            0x800E4894 => {
                cyc += 2;
                let b_taken = p.r[22] != p.r[2];
                cur_pc = if b_taken { 0x800E48AC } else { 0x800E489C };
            }
            0x800E489C => {
                cyc += 4;
                p.r[8] = 0x00000001;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[8] as u8);
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                cur_pc = 0x800E48B4;
            }
            0x800E48AC => {
                cyc += 2;
                p.w8(p.r[19].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                cur_pc = 0x800E48B4;
            }
            0x800E48B4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800E48D4 } else { 0x800E48BC };
            }
            0x800E48BC => {
                cyc += 2;
                let b_taken = p.r[22] == p.r[2];
                cur_pc = if b_taken { 0x800E48D4 } else { 0x800E48C4 };
            }
            0x800E48C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E4974; return; }
                cur_pc = 0x800E48D4;
            }
            0x800E48D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x55550000;
                cur_pc = if b_taken { 0x800E48FC } else { 0x800E48E4 };
            }
            0x800E48E4 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[3] = p.r[20];
                cur_pc = if b_taken { 0x800E48F0 } else { 0x800E48EC };
            }
            0x800E48EC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E48F0;
            }
            0x800E48F0 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x55550000;
                cur_pc = if b_taken { 0x800E4928 } else { 0x800E48FC };
            }
            0x800E48FC => {
                cyc += 11;
                p.r[2] = p.r[2] | 0x5556;
                p.op_mult(p.r[20], p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = ((p.r[20] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.cycles = cyc; p.pc = 0x800E4960; return;
            }
            0x800E4928 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 1365 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E4954; return; }
                cur_pc = 0x800E4934;
            }
            0x800E4934 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[20] >> 31;
                p.r[2] = p.r[20].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800E4964; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4954(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4954 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                cur_pc = 0x800E4960;
            }
            0x800E4960 => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                cur_pc = 0x800E4964;
            }
            0x800E4964 => {
                cyc += 2;
                p.r[31] = 0x800E496C;
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E496C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                cur_pc = 0x800E4974;
            }
            0x800E4974 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E498C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E498C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800E4A00 } else { 0x800E499C };
            }
            0x800E499C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E49FC } else { 0x800E49AC };
            }
            0x800E49AC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E49CC } else { 0x800E49BC };
            }
            0x800E49BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E49E4 } else { 0x800E49CC };
            }
            0x800E49CC => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800E4A00 } else { 0x800E49D4 };
            }
            0x800E49D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800E4A00 } else { 0x800E49E4 };
            }
            0x800E49E4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[31] = 0x800E49FC;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E49FC => {
                cyc += 1;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x800E4A00;
            }
            0x800E4A00 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4A80 } else { 0x800E4A08 };
            }
            0x800E4A08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4A80 } else { 0x800E4A18 };
            }
            0x800E4A18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4A44 } else { 0x800E4A28 };
            }
            0x800E4A28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E4A60 } else { 0x800E4A38 };
            }
            0x800E4A38 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000200);
                cur_pc = 0x800E4A6C;
            }
            0x800E4A44 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4A60 } else { 0x800E4A54 };
            }
            0x800E4A54 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000200);
                cur_pc = 0x800E4A6C;
            }
            0x800E4A60 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                cur_pc = 0x800E4A6C;
            }
            0x800E4A6C => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[31] = 0x800E4A78;
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E4A78 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                cur_pc = 0x800E4A80;
            }
            0x800E4A80 => {
                cyc += 18;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0xEA0E0000;
                p.r[3] = 0xEA0EA0EB;
                p.op_mult(p.r[2], p.r[3]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.cycles = cyc; p.pc = if b_taken { 0x800E4B60 } else { 0x800E4AC8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4ac8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4AC8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4B60 } else { 0x800E4AE4 };
            }
            0x800E4AE4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E4AF8 } else { 0x800E4AF4 };
            }
            0x800E4AF4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E4AF8;
            }
            0x800E4AF8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 342 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E4B0C } else { 0x800E4B04 };
            }
            0x800E4B04 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x800E4B10;
            }
            0x800E4B0C => {
                cyc += 1;
                p.r[2] = p.r[2] ^ 0x1;
                cur_pc = 0x800E4B10;
            }
            0x800E4B10 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E4B60 } else { 0x800E4B1C };
            }
            0x800E4B1C => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[30].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E4B48 } else { 0x800E4B38 };
            }
            0x800E4B38 => {
                cyc += 4;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800E4B5C;
            }
            0x800E4B48 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E4B5C;
            }
            0x800E4B5C => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E4B60;
            }
            0x800E4B60 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800E4B7C } else { 0x800E4B78 };
            }
            0x800E4B78 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800E4B7C;
            }
            0x800E4B7C => {
                cyc += 2;
                p.r[31] = 0x800E4B84;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E4B84 => {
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
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E4C5C } else { 0x800E4BCC };
            }
            0x800E4BCC => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[6] = p.r[20];
                cur_pc = if b_taken { 0x800E4BD8 } else { 0x800E4BD4 };
            }
            0x800E4BD4 => {
                cyc += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                cur_pc = 0x800E4BD8;
            }
            0x800E4BD8 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < 1024 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E4C08 } else { 0x800E4BE4 };
            }
            0x800E4BE4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = if b_taken { 0x800E4C5C } else { 0x800E4BFC };
            }
            0x800E4BFC => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x800E4C5C;
            }
            0x800E4C08 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4C40 } else { 0x800E4C10 };
            }
            0x800E4C10 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800E4C5C;
            }
            0x800E4C40 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[3] as i32) >> 1) as u32;
                cur_pc = 0x800E4C5C;
            }
            0x800E4C5C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[19];
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800E4C74;
                p.cycles = cyc; p.pc = 0x800E4D6C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4c74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4C74 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4C88 } else { 0x800E4C84 };
            }
            0x800E4C84 => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000012), 0u32 as u16);
                cur_pc = 0x800E4C88;
            }
            0x800E4C88 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E4CBC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x800E4CCC } else { 0x800E4CC8 };
            }
            0x800E4CC8 => {
                cyc += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                cur_pc = 0x800E4CCC;
            }
            0x800E4CCC => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x800E4CE8 } else { 0x800E4CD8 };
            }
            0x800E4CD8 => {
                cyc += 4;
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x00000001;
                cur_pc = 0x800E4D38;
            }
            0x800E4CE8 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                cur_pc = if b_taken { 0x800E4D00 } else { 0x800E4CF4 };
            }
            0x800E4CF4 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x00000002;
                cur_pc = 0x800E4D38;
            }
            0x800E4D00 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                cur_pc = if b_taken { 0x800E4D18 } else { 0x800E4D0C };
            }
            0x800E4D0C => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x00000003;
                cur_pc = 0x800E4D38;
            }
            0x800E4D18 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 1536 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                cur_pc = if b_taken { 0x800E4D30 } else { 0x800E4D24 };
            }
            0x800E4D24 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x00000003;
                cur_pc = 0x800E4D38;
            }
            0x800E4D30 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x00000005;
                cur_pc = 0x800E4D38;
            }
            0x800E4D38 => {
                cyc += 3;
                p.r[6] = 0x00000002;
                p.r[31] = 0x800E4D44;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800E4D44 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E4D54 => {
                cyc += 6;
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000006), 0u32 as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E4D6C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x000000B4;
                cur_pc = if b_taken { 0x800E4D84 } else { 0x800E4D80 };
            }
            0x800E4D80 => {
                cyc += 1;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x800E4D84;
            }
            0x800E4D84 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E4D8C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = p.r[20] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                cur_pc = if b_taken { 0x800E4DC4 } else { 0x800E4DBC };
            }
            0x800E4DBC => {
                cyc += 2;
                p.r[17] = p.r[19].wrapping_add(0x00000114);
                cur_pc = 0x800E4DC8;
            }
            0x800E4DC4 => {
                cyc += 1;
                p.r[17] = p.r[19].wrapping_add(0x0000009C);
                cur_pc = 0x800E4DC8;
            }
            0x800E4DC8 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[16]);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[7] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E4E00 } else { 0x800E4DE4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4de4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4DE4 => {
                cyc += 4;
                p.w32(p.r[17], p.r[16]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[18]);
                p.r[31] = 0x800E4DF4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4DF4 => {
                cyc += 3;
                p.r[2] = !p.r[2];
                p.r[2] = p.r[2] & 0x3;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800E4E00;
            }
            0x800E4E00 => {
                cyc += 2;
                p.r[31] = 0x800E4E08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4E08 => {
                cyc += 17;
                p.r[3] = 0x2E8B0000;
                p.r[3] = 0x2E8BA2E9;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = if p.r[5] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x800E4E84 } else { 0x800E4E4C };
            }
            0x800E4E4C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB28));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E4E64 => {
                cyc += 2;
                p.r[16] = 0x00000071;
                cur_pc = 0x800E4E88;
            }
            0x800E4E6C => {
                cyc += 2;
                p.r[16] = 0x00000044;
                cur_pc = 0x800E4E88;
            }
            0x800E4E74 => {
                cyc += 2;
                p.r[16] = 0x0000002D;
                cur_pc = 0x800E4E88;
            }
            0x800E4E7C => {
                cyc += 2;
                p.r[16] = 0x00000016;
                cur_pc = 0x800E4E88;
            }
            0x800E4E84 => {
                cyc += 1;
                p.r[16] = 0x00000005;
                cur_pc = 0x800E4E88;
            }
            0x800E4E88 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800E4E98 } else { 0x800E4E90 };
            }
            0x800E4E90 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                cur_pc = if b_taken { 0x800E4EBC } else { 0x800E4E98 };
            }
            0x800E4E98 => {
                cyc += 2;
                p.r[31] = 0x800E4EA0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4EA0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4EB0 } else { 0x800E4EAC };
            }
            0x800E4EAC => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800E4EB0;
            }
            0x800E4EB0 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[16] as u16);
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x800E4EC4;
            }
            0x800E4EBC => {
                cyc += 2;
                p.w16(p.r[17].wrapping_add(0x00000020), 0u32 as u16);
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x800E4EC4;
            }
            0x800E4EC4 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4EF4 } else { 0x800E4ED0 };
            }
            0x800E4ED0 => {
                cyc += 2;
                p.r[31] = 0x800E4ED8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4ED8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E4EE8 } else { 0x800E4EE4 };
            }
            0x800E4EE4 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800E4EE8;
            }
            0x800E4EE8 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[16] as u16);
                p.r[2] = 0x00000155;
                cur_pc = 0x800E4EFC;
            }
            0x800E4EF4 => {
                cyc += 2;
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.r[2] = 0x00000155;
                cur_pc = 0x800E4EFC;
            }
            0x800E4EFC => {
                cyc += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[4] = p.r[19];
                p.r[31] = 0x800E4F0C;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x800E4F30; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4f0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E4F0C => {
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
            0x800E4F30 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800E4F4C } else { 0x800E4F44 };
            }
            0x800E4F44 => {
                cyc += 2;
                p.r[16] = p.r[4].wrapping_add(0x00000114);
                cur_pc = 0x800E4F50;
            }
            0x800E4F4C => {
                cyc += 1;
                p.r[16] = p.r[4].wrapping_add(0x0000009C);
                cur_pc = 0x800E4F50;
            }
            0x800E4F50 => {
                cyc += 7;
                p.r[2] = 0x00000155;
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E4FC8 } else { 0x800E4F6C };
            }
            0x800E4F6C => {
                cyc += 2;
                p.r[31] = 0x800E4F74;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4F74 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E4FA0 } else { 0x800E4F9C };
            }
            0x800E4F9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E4F9C); return;
            }
            0x800E4FA0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E4FB8 } else { 0x800E4FAC };
            }
            0x800E4FAC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E4FB8 } else { 0x800E4FB4 };
            }
            0x800E4FB4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E4FB4); return;
            }
            0x800E4FB8 => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800E5038;
            }
            0x800E4FC8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E503C } else { 0x800E4FDC };
            }
            0x800E4FDC => {
                cyc += 2;
                p.r[31] = 0x800E4FE4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E4FE4 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E5010 } else { 0x800E500C };
            }
            0x800E500C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E500C); return;
            }
            0x800E5010 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E5028 } else { 0x800E501C };
            }
            0x800E501C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E5028 } else { 0x800E5024 };
            }
            0x800E5024 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5024); return;
            }
            0x800E5028 => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800E5038;
            }
            0x800E5038 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000028), p.r[2] as u16);
                cur_pc = 0x800E503C;
            }
            0x800E503C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E50AC; return; }
                cur_pc = 0x800E5050;
            }
            0x800E5050 => {
                cyc += 2;
                p.r[31] = 0x800E5058;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E5058 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E5084 } else { 0x800E5080 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5080(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5080 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5080); return;
            }
            0x800E5084 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E509C } else { 0x800E5090 };
            }
            0x800E5090 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E509C } else { 0x800E5098 };
            }
            0x800E5098 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5098); return;
            }
            0x800E509C => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800E511C;
            }
            0x800E50AC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E5120 } else { 0x800E50C0 };
            }
            0x800E50C0 => {
                cyc += 2;
                p.r[31] = 0x800E50C8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E50C8 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E50F4 } else { 0x800E50F0 };
            }
            0x800E50F0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E50F0); return;
            }
            0x800E50F4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E510C } else { 0x800E5100 };
            }
            0x800E5100 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E510C } else { 0x800E5108 };
            }
            0x800E5108 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5108); return;
            }
            0x800E510C => {
                cyc += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800E511C;
            }
            0x800E511C => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                cur_pc = 0x800E5120;
            }
            0x800E5120 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E5134 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5];
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800E5184 } else { 0x800E5168 };
            }
            0x800E5168 => {
                cyc += 7;
                p.r[16] = p.r[20].wrapping_add(0x00000114);
                p.r[21] = p.r[20].wrapping_add(0x000006DC);
                p.r[18] = p.r[20].wrapping_add(0x0000014C);
                p.r[2] = p.r[20].wrapping_add(0x0000009C);
                p.r[19] = p.r32(p.r[20].wrapping_add(0x0000008C));
                cur_pc = 0x800E5198;
            }
            0x800E5184 => {
                cyc += 5;
                p.r[16] = p.r[20].wrapping_add(0x0000009C);
                p.r[21] = p.r[20].wrapping_add(0x0000071C);
                p.r[18] = p.r[20].wrapping_add(0x000004FC);
                p.r[2] = p.r[20].wrapping_add(0x0000006C);
                p.r[19] = 0x00000000;
                cur_pc = 0x800E5198;
            }
            0x800E5198 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800E55FC; return; }
                cur_pc = 0x800E51A8;
            }
            0x800E51A8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E51BC } else { 0x800E51B0 };
            }
            0x800E51B0 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000064)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E51E8;
            }
            0x800E51BC => {
                cyc += 11;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000064)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E51E8;
            }
            0x800E51E8 => {
                cyc += 14;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[21]) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5224; return; }
                cur_pc = 0x800E5220;
            }
            0x800E5220 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5220); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5224(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5224 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E523C } else { 0x800E5230 };
            }
            0x800E5230 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E523C } else { 0x800E5238 };
            }
            0x800E5238 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5238); return;
            }
            0x800E523C => {
                cyc += 7;
                p.r[5] = p.lo;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E525C } else { 0x800E5258 };
            }
            0x800E5258 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E525C;
            }
            0x800E525C => {
                cyc += 8;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000C8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5280 } else { 0x800E527C };
            }
            0x800E527C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E527C); return;
            }
            0x800E5280 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E5298 } else { 0x800E528C };
            }
            0x800E528C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E5298 } else { 0x800E5294 };
            }
            0x800E5294 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5294); return;
            }
            0x800E5298 => {
                cyc += 7;
                p.r[5] = p.lo;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E52B8 } else { 0x800E52B4 };
            }
            0x800E52B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E52B8;
            }
            0x800E52B8 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x800E52C4 } else { 0x800E52C0 };
            }
            0x800E52C0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E52C4;
            }
            0x800E52C4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5324 } else { 0x800E52D0 };
            }
            0x800E52D0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E52F4 } else { 0x800E52E4 };
            }
            0x800E52E4 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                cur_pc = if b_taken { 0x800E52FC } else { 0x800E52EC };
            }
            0x800E52EC => {
                cyc += 2;
                cur_pc = 0x800E5314;
            }
            0x800E52F4 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                cur_pc = if b_taken { 0x800E5314 } else { 0x800E52FC };
            }
            0x800E52FC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E5324;
            }
            0x800E5314 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800E5324;
            }
            0x800E5324 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0x0000005A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5338;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800E5338 => {
                cyc += 8;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[18].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E5358;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E5358 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x800E5374 } else { 0x800E5360 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5360(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5360 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5390 } else { 0x800E536C };
            }
            0x800E536C => {
                cyc += 2;
                p.r[19] = p.r[17];
                cur_pc = 0x800E5390;
            }
            0x800E5374 => {
                cyc += 5;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E538C } else { 0x800E5388 };
            }
            0x800E5388 => {
                cyc += 1;
                p.r[3] = p.r[19];
                cur_pc = 0x800E538C;
            }
            0x800E538C => {
                cyc += 1;
                p.r[19] = p.r[3];
                cur_pc = 0x800E5390;
            }
            0x800E5390 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[5] = 0u32.wrapping_sub(p.r[19]);
                p.r[6] = 0x0000005A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E53A8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800E53A8 => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E55D4; return; }
                cur_pc = 0x800E53BC;
            }
            0x800E53BC => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5554; return; }
                cur_pc = 0x800E53EC;
            }
            0x800E53EC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000B8));
                                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E5400 } else { 0x800E53FC };
            }
            0x800E53FC => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                cur_pc = 0x800E5400;
            }
            0x800E5400 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[4] = ((p.r[3] as i32) >> 3) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E541C } else { 0x800E5418 };
            }
            0x800E5418 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E541C;
            }
            0x800E541C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5444 } else { 0x800E5428 };
            }
            0x800E5428 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[18] = ((p.r[3] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800E54EC; return;
            }
            0x800E5444 => {
                cyc += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E547C } else { 0x800E5478 };
            }
            0x800E5478 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5478); return;
            }
            0x800E547C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E5494 } else { 0x800E5488 };
            }
            0x800E5488 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E5494 } else { 0x800E5490 };
            }
            0x800E5490 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E5490); return;
            }
            0x800E5494 => {
                cyc += 14;
                p.r[17] = p.lo;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E54D0 } else { 0x800E54CC };
            }
            0x800E54CC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E54CC); return;
            }
            0x800E54D0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E54E8; return; }
                cur_pc = 0x800E54DC;
            }
            0x800E54DC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800E54E8; return; }
                cur_pc = 0x800E54E4;
            }
            0x800E54E4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E54E4); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e54e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E54E8 => {
                cyc += 1;
                p.r[18] = p.lo;
                cur_pc = 0x800E54EC;
            }
            0x800E54EC => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5500;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800E5500 => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E5514 } else { 0x800E5510 };
            }
            0x800E5510 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800E5514;
            }
            0x800E5514 => {
                cyc += 7;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w16(p.r[16].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5530;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800E5530 => {
                cyc += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E5544 } else { 0x800E5540 };
            }
            0x800E5540 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800E5544;
            }
            0x800E5544 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w16(p.r[16].wrapping_add(0x00000032), p.r[2] as u16);
                cur_pc = 0x800E55FC;
            }
            0x800E5554 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800E55E4 } else { 0x800E5578 };
            }
            0x800E5578 => {
                cyc += 23;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000028), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[3] as u16);
                cur_pc = 0x800E55FC;
            }
            0x800E55D4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800E55FC } else { 0x800E55E4 };
            }
            0x800E55E4 => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[16]);
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[20];
                p.r[31] = 0x800E55FC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800E55FC => {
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
            0x800E5628 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF18);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x000000F8)) as u32;
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[20]);
                p.r[20] = 0x00000000;
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x000000E4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000D8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000D4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[7]);
                let b_taken = p.r[2] != 0u32;
                p.w16(p.r[29].wrapping_add(0x00000078), p.r[8] as u16);
                cur_pc = if b_taken { 0x800E56C4 } else { 0x800E567C };
            }
            0x800E567C => {
                cyc += 2;
                p.r[31] = 0x800E5684;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E5684 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x00000010;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E56A0 } else { 0x800E569C };
            }
            0x800E569C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E569C); return;
            }
            0x800E56A0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E56B8 } else { 0x800E56AC };
            }
            0x800E56AC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E56B8 } else { 0x800E56B4 };
            }
            0x800E56B4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E56B4); return;
            }
            0x800E56B8 => {
                cyc += 3;
                p.r[9] = p.lo;
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[9]);
                p.cycles = cyc; p.pc = 0x800E570C; return;
            }
            0x800E56C4 => {
                cyc += 2;
                p.r[31] = 0x800E56CC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E56CC => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x00000006;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E56E8; return; }
                cur_pc = 0x800E56E4;
            }
            0x800E56E4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E56E4); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e56e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E56E8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E5700 } else { 0x800E56F4 };
            }
            0x800E56F4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E5700 } else { 0x800E56FC };
            }
            0x800E56FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E56FC); return;
            }
            0x800E5700 => {
                cyc += 3;
                p.r[8] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[8]);
                cur_pc = 0x800E570C;
            }
            0x800E570C => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[9] != 0u32;
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x800E572C } else { 0x800E571C };
            }
            0x800E571C => {
                cyc += 4;
                p.w8(p.r[29].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000029), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x0000002A), p.r[2] as u8);
                cur_pc = 0x800E5738;
            }
            0x800E572C => {
                cyc += 3;
                p.w8(p.r[29].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000029), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000002A), 0u32 as u8);
                cur_pc = 0x800E5738;
            }
            0x800E5738 => {
                cyc += 6;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.w8(p.r[29].wrapping_add(0x00000060), 0u32 as u8);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x800E5750;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CFD0; return;
            }
            0x800E5750 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                cur_pc = if b_taken { 0x800E577C } else { 0x800E5760 };
            }
            0x800E5760 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[3] = 0x00000064;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E5780 } else { 0x800E5778 };
            }
            0x800E5778 => {
                cyc += 1;
                p.r[17] = p.r[17] << 1;
                cur_pc = 0x800E577C;
            }
            0x800E577C => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800E5780;
            }
            0x800E5780 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000061);
                p.r[31] = 0x800E578C;
                p.r[6] = p.r[29].wrapping_add(0x00000064);
                p.cycles = cyc; p.pc = 0x8011D2C8; return;
            }
            0x800E578C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E5798;
            }
            0x800E5798 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5814 } else { 0x800E57A8 };
            }
            0x800E57A8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E57B4;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800E57B4 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[9] = 0x00000001;
                p.w8(p.r[29].wrapping_add(0x00000080), p.r[9] as u8);
                p.r[31] = 0x800E57C8;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800E57C8 => {
                cyc += 13;
                p.r[19] = p.r[2];
                p.r[8] = p.r[19].wrapping_add(0x000006DC);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[8]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000010C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r[19].wrapping_add(0x0000014C);
                p.r[9] = p.r[19].wrapping_add(0x00000151);
                p.r[8] = p.r[19].wrapping_add(0x00000153);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[9]);
                p.r[9] = p.r[19].wrapping_add(0x00000154);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[8]);
                p.r[31] = 0x800E57FC;
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[9]);
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800E57FC => {
                cyc += 6;
                p.r[30] = p.r32(p.r[19].wrapping_add(0x00000090));
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[22] = p.r[19].wrapping_add(0x0000009C);
                p.r[21] = p.r[19].wrapping_add(0x000007C8);
                p.r[23] = p.r[2];
                cur_pc = 0x800E5878;
            }
            0x800E5814 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E5820;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800E5820 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E582C;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800E582C => {
                cyc += 12;
                p.r[20] = p.r[2];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r[20].wrapping_add(0x000004FC);
                p.r[9] = p.r[20].wrapping_add(0x0000071C);
                p.r[8] = p.r[20].wrapping_add(0x00000501);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[9]);
                p.r[9] = p.r[20].wrapping_add(0x00000503);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[8]);
                p.r[8] = p.r[20].wrapping_add(0x00000504);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[9]);
                p.r[31] = 0x800E585C;
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[8]);
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800E585C => {
                cyc += 7;
                p.r[9] = p.r8(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[22] = p.r[20].wrapping_add(0x0000006C);
                p.r[21] = p.r[20].wrapping_add(0x00000808);
                p.r[23] = p.r[2];
                p.w8(p.r[29].wrapping_add(0x00000080), p.r[9] as u8);
                p.r[30] = p.r32(p.r[20].wrapping_add(0x00000030));
                p.r[8] = p.r32(p.r[20].wrapping_add(0x00000098));
                cur_pc = 0x800E5878;
            }
            0x800E5878 => {
                cyc += 6;
                                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[8]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[2] = 0x00000001;
                let b_taken = p.r[9] != p.r[2];
                p.r[2] = if (p.r[17] as i32) < 11 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800E5910 } else { 0x800E5890 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5890(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5890 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x51EB0000;
                cur_pc = if b_taken { 0x800E5910 } else { 0x800E5898 };
            }
            0x800E5898 => {
                cyc += 25;
                p.r[5] = p.r[5] | 0x851F;
                p.r[2] = p.r[17] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 4;
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000007A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 3) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[16] = p.r[4].wrapping_add(0x00000028);
                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[5]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = p.r[9] == 0u32;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800E5910 } else { 0x800E58FC };
            }
            0x800E58FC => {
                cyc += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x800E5910;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E5F24; return;
            }
            0x800E5910 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5978 } else { 0x800E5920 };
            }
            0x800E5920 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E5930;
            }
            0x800E5930 => {
                cyc += 5;
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5948 } else { 0x800E5944 };
            }
            0x800E5944 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800E5948;
            }
            0x800E5948 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[19].wrapping_add(0x000006FC);
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E5958;
            }
            0x800E5958 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E5964;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x800E5964 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E5970;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800E5970 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E5EF0; return;
            }
            0x800E5978 => {
                cyc += 4;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000080)) as u32;
                                let b_taken = p.r[8] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E5988;
            }
            0x800E5988 => {
                cyc += 2;
                p.r[31] = 0x800E5990;
                p.cycles = cyc; p.pc = 0x8011E214; return;
            }
            0x800E5990 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x800E59A4 } else { 0x800E599C };
            }
            0x800E599C => {
                cyc += 2;
                let b_taken = p.r[30] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E59A4;
            }
            0x800E59A4 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[4] = p.r[23];
                p.r[31] = 0x800E59B4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = 0x80114C5C; return;
            }
            0x800E59B4 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EF0; return; }
                cur_pc = 0x800E59BC;
            }
            0x800E59BC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5A00 } else { 0x800E59C4 };
            }
            0x800E59C4 => {
                cyc += 2;
                p.r[31] = 0x800E59CC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E59CC => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[3] = p.r[17].wrapping_add(0xFFFFFFF9);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5A00 } else { 0x800E59E0 };
            }
            0x800E59E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000015)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0x00000004;
                cur_pc = if b_taken { 0x800E5A00 } else { 0x800E59F0 };
            }
            0x800E59F0 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[31] = 0x800E5A00;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E5A00 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[3] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800E5A34; return; }
                cur_pc = 0x800E5A08;
            }
            0x800E5A08 => {
                cyc += 2;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800E5A18 } else { 0x800E5A10 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5a10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5A10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5A28 } else { 0x800E5A18 };
            }
            0x800E5A18 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E5A2C } else { 0x800E5A20 };
            }
            0x800E5A20 => {
                cyc += 2;
                p.r[4] = 0x00000003;
                cur_pc = 0x800E5A2C;
            }
            0x800E5A28 => {
                cyc += 1;
                p.r[4] = 0x00000008;
                cur_pc = 0x800E5A2C;
            }
            0x800E5A2C => {
                cyc += 2;
                p.r[31] = 0x800E5A34;
                p.r[5] = p.r[23].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x800E5A34 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] >> 31;
                cur_pc = if b_taken { 0x800E5A4C } else { 0x800E5A44 };
            }
            0x800E5A44 => {
                cyc += 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800E5A4C;
            }
            0x800E5A4C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5A7C } else { 0x800E5A5C };
            }
            0x800E5A5C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5A7C } else { 0x800E5A6C };
            }
            0x800E5A6C => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800E5A78 } else { 0x800E5A74 };
            }
            0x800E5A74 => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(0x00000003);
                cur_pc = 0x800E5A78;
            }
            0x800E5A78 => {
                cyc += 1;
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x800E5A7C;
            }
            0x800E5A7C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E5ABC } else { 0x800E5A8C };
            }
            0x800E5A8C => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000098));
                                let b_taken = p.r[9] == 0u32;
                cur_pc = if b_taken { 0x800E5ABC } else { 0x800E5A9C };
            }
            0x800E5A9C => {
                cyc += 5;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[8] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800E5ABC } else { 0x800E5AB0 };
            }
            0x800E5AB0 => {
                cyc += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.w8(p.r[9], p.r[8] as u8);
                cur_pc = 0x800E5ABC;
            }
            0x800E5ABC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A8));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EA0; return; }
                cur_pc = 0x800E5ACC;
            }
            0x800E5ACC => {
                cyc += 2;
                p.r[31] = 0x800E5AD4;
                p.cycles = cyc; p.pc = 0x8011EDC4; return;
            }
            0x800E5AD4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5B3C } else { 0x800E5AE0 };
            }
            0x800E5AE0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5B08 } else { 0x800E5AF0 };
            }
            0x800E5AF0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                cur_pc = 0x800E5B3C;
            }
            0x800E5B08 => {
                cyc += 5;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[9] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800E5B3C } else { 0x800E5B1C };
            }
            0x800E5B1C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000008C)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w16(p.r[18].wrapping_add(0x0000008C), p.r[2] as u16);
                cur_pc = 0x800E5B3C;
            }
            0x800E5B3C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E5B84 } else { 0x800E5B4C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5b4c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5B4C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5B84 } else { 0x800E5B5C };
            }
            0x800E5B5C => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[8] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E5B84 } else { 0x800E5B6C };
            }
            0x800E5B6C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5B84 } else { 0x800E5B74 };
            }
            0x800E5B74 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                cur_pc = 0x800E5B84;
            }
            0x800E5B84 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800E5C20 } else { 0x800E5B94 };
            }
            0x800E5B94 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5C20 } else { 0x800E5BA4 };
            }
            0x800E5BA4 => {
                cyc += 2;
                p.r[31] = 0x800E5BAC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x800E5BAC => {
                cyc += 2;
                p.r[31] = 0x800E5BB4;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800E5BB4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800E5BC0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800E5BC0 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000090));
                                let b_taken = p.r[9] == 0u32;
                cur_pc = if b_taken { 0x800E5BF0 } else { 0x800E5BD0 };
            }
            0x800E5BD0 => {
                cyc += 5;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[8] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800E5BF0 } else { 0x800E5BE4 };
            }
            0x800E5BE4 => {
                cyc += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.w8(p.r[9], p.r[8] as u8);
                cur_pc = 0x800E5BF0;
            }
            0x800E5BF0 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                let b_taken = p.r[9] == 0u32;
                cur_pc = if b_taken { 0x800E5C20 } else { 0x800E5C00 };
            }
            0x800E5C00 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5C1C } else { 0x800E5C10 };
            }
            0x800E5C10 => {
                cyc += 3;
                p.w32(p.r[19].wrapping_add(0x000000CC), 0u32);
                cur_pc = 0x800E5C20;
            }
            0x800E5C1C => {
                cyc += 1;
                p.w32(p.r[20].wrapping_add(0x00000098), 0u32);
                cur_pc = 0x800E5C20;
            }
            0x800E5C20 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EA0; return; }
                cur_pc = 0x800E5C30;
            }
            0x800E5C30 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                p.r[2] = p.r8(p.r[8]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EA0; return; }
                cur_pc = 0x800E5C50;
            }
            0x800E5C50 => {
                cyc += 2;
                p.r[31] = 0x800E5C58;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E5C58 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x800E5C74 } else { 0x800E5C64 };
            }
            0x800E5C64 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000000F0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5EA0; return; }
                cur_pc = 0x800E5C74;
            }
            0x800E5C74 => {
                cyc += 2;
                let b_taken = p.r[30] != p.r[2];
                cur_pc = if b_taken { 0x800E5C88 } else { 0x800E5C7C };
            }
            0x800E5C7C => {
                cyc += 3;
                p.r[17] = 0x00000006;
                p.r[9] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[9]);
                cur_pc = 0x800E5C88;
            }
            0x800E5C88 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[8] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800E5E30 } else { 0x800E5C98 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5c98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5C98 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E5E30; return; }
                cur_pc = 0x800E5CA0;
            }
            0x800E5CA0 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000068));
                                let b_taken = p.r[9] == 0u32;
                p.r[2] = 0x00001000;
                cur_pc = if b_taken { 0x800E5CD4 } else { 0x800E5CB0 };
            }
            0x800E5CB0 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[9]);
                                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000004));
                                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000008));
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                cur_pc = 0x800E5CE0;
            }
            0x800E5CD4 => {
                cyc += 3;
                p.w16(p.r[29].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                cur_pc = 0x800E5CE0;
            }
            0x800E5CE0 => {
                cyc += 3;
                p.r[4] = p.r[23].wrapping_add(0x000000A8);
                p.r[31] = 0x800E5CEC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8011C8E4; return;
            }
            0x800E5CEC => {
                cyc += 2;
                p.r[31] = 0x800E5CF4;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800E5CF4 => {
                cyc += 5;
                p.r[16] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[16];
                p.r[5] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x800E5D08;
                p.r[6] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E5D08 => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[30] != p.r[2];
                p.r[2] = 0x00001000;
                cur_pc = if b_taken { 0x800E5DE4 } else { 0x800E5D14 };
            }
            0x800E5D14 => {
                cyc += 10;
                p.w16(p.r[29].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000038), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000003A), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000003C), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), 0u32);
                p.r[31] = 0x800E5D3C;
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.cycles = cyc; p.pc = 0x8011C3EC; return;
            }
            0x800E5D3C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5D64 } else { 0x800E5D48 };
            }
            0x800E5D48 => {
                cyc += 2;
                p.r[31] = 0x800E5D50;
                p.cycles = cyc; p.pc = 0x801108F8; return;
            }
            0x800E5D50 => {
                cyc += 2;
                p.r[31] = 0x800E5D58;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011090C; return;
            }
            0x800E5D58 => {
                cyc += 3;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[16] = 0x0000000A;
                cur_pc = 0x800E5D6C;
            }
            0x800E5D64 => {
                cyc += 2;
                p.r[19] = p.r32(p.r[23].wrapping_add(0x0000011C));
                p.r[16] = 0x0000001E;
                cur_pc = 0x800E5D6C;
            }
            0x800E5D6C => {
                cyc += 2;
                p.r[31] = 0x800E5D74;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800E5D74 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800E5DB0 } else { 0x800E5D80 };
            }
            0x800E5D80 => {
                cyc += 12;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[7] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[29].wrapping_add(0x00000040);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000064;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800E5DB0;
                p.r[5] = p.r[8].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800E5DB0 => {
                cyc += 8;
                p.r[2] = 0x00000003;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[16] = p.r[23].wrapping_add(0x000000A8);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.w8(p.r[9], p.r[2] as u8);
                p.r[31] = 0x800E5DD0;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800E5DD0 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E5DDC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800E5DDC => {
                cyc += 2;
                cur_pc = 0x800E5E1C;
            }
            0x800E5DE4 => {
                cyc += 2;
                p.r[31] = 0x800E5DEC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801152E0; return;
            }
            0x800E5DEC => {
                cyc += 9;
                p.r[4] = p.r[23];
                p.r[5] = p.r[2];
                p.r[6] = p.r[16];
                p.r[7] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x000000C8;
                p.r[31] = 0x800E5E10;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014B504; return;
            }
            0x800E5E10 => {
                cyc += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[2] = 0x00000004;
                p.w8(p.r[8], p.r[2] as u8);
                cur_pc = 0x800E5E1C;
            }
            0x800E5E1C => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5E24 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5e24(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E5E24 => {
                cyc += 3;
                p.w32(p.r[23].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x800E5EA0;
            }
            0x800E5E30 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0x00000004;
                cur_pc = if b_taken { 0x800E5EA0 } else { 0x800E5E40 };
            }
            0x800E5E40 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[31] = 0x800E5E50;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E5E50 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800E5EA0 } else { 0x800E5E68 };
            }
            0x800E5E68 => {
                cyc += 6;
                p.r[6] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000003;
                p.r[6] = p.r[6] << 24;
                p.r[31] = 0x800E5E80;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x80124718; return;
            }
            0x800E5E80 => {
                cyc += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000003;
                p.r[4] = p.r[9].wrapping_add(0x00000020);
                p.w8(p.r[8], p.r[2] as u8);
                p.r[31] = 0x800E5EA0;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x800E5EA0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E5EF0 } else { 0x800E5EB0 };
            }
            0x800E5EB0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E5EF0 } else { 0x800E5EC0 };
            }
            0x800E5EC0 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E5EF0 } else { 0x800E5EEC };
            }
            0x800E5EEC => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x0000001A), 0u32 as u16);
                cur_pc = 0x800E5EF0;
            }
            0x800E5EF0 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000E4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000CC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[29] = p.r[29].wrapping_add(0x000000E8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E5F24 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7];
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800E5F4C } else { 0x800E5F40 };
            }
            0x800E5F40 => {
                cyc += 3;
                p.r[16] = p.r[4].wrapping_add(0x00000234);
                p.r[4] = p.r[4].wrapping_add(0x0000014C);
                cur_pc = 0x800E5F54;
            }
            0x800E5F4C => {
                cyc += 2;
                p.r[16] = p.r[4].wrapping_add(0x000000D8);
                p.r[4] = p.r[4].wrapping_add(0x000004FC);
                cur_pc = 0x800E5F54;
            }
            0x800E5F54 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000364);
                cur_pc = if b_taken { 0x800E5F7C } else { 0x800E5F70 };
            }
            0x800E5F70 => {
                cyc += 3;
                p.r[2] = p.r[17] >> 31;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800E5F7C;
            }
            0x800E5F7C => {
                cyc += 3;
                p.r[5] = p.r[6];
                p.r[31] = 0x800E5F88;
                p.r[6] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E5F88 => {
                cyc += 7;
                p.r[2] = if (p.r[17] as i32) < 40 { 1 } else { 0 };
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[17] as u16);
                p.w8(p.r[16].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000078;
                cur_pc = if b_taken { 0x800E5FE0 } else { 0x800E5FA4 };
            }
            0x800E5FA4 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 801 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x51EB0000;
                cur_pc = if b_taken { 0x800E5FB8 } else { 0x800E5FB0 };
            }
            0x800E5FB0 => {
                cyc += 2;
                p.r[2] = 0x0000012C;
                cur_pc = 0x800E5FE0;
            }
            0x800E5FB8 => {
                cyc += 10;
                p.r[3] = p.r[3] | 0x851F;
                p.r[2] = 0x00000320;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 8) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0x0000012C;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800E5FE0;
            }
            0x800E5FE0 => {
                cyc += 7;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E5FFC => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.cycles = cyc; p.pc = if b_taken { 0x800E6058 } else { 0x800E603C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

