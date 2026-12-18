// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E70B4 {
        if v_pc < 0x800E6830 {
            if v_pc >= 0x800E603C && v_pc <= 0x800E61BC { f_800e603c(p); return; }
            if v_pc >= 0x800E61C4 && v_pc <= 0x800E6328 { f_800e61c4(p); return; }
            if v_pc >= 0x800E632C && v_pc <= 0x800E645C { f_800e632c(p); return; }
            if v_pc >= 0x800E646C && v_pc <= 0x800E65DC { f_800e646c(p); return; }
            if v_pc >= 0x800E65E8 && v_pc <= 0x800E67FC { f_800e65e8(p); return; }
        } else {
            if v_pc >= 0x800E6830 && v_pc <= 0x800E6A0C { f_800e6830(p); return; }
            if v_pc >= 0x800E6A28 && v_pc <= 0x800E6C00 { f_800e6a28(p); return; }
            if v_pc >= 0x800E6C08 && v_pc <= 0x800E6D98 { f_800e6c08(p); return; }
            if v_pc >= 0x800E6DB4 && v_pc <= 0x800E6F04 { f_800e6db4(p); return; }
            if v_pc >= 0x800E6F0C && v_pc <= 0x800E70A8 { f_800e6f0c(p); return; }
        }
    } else {
        if v_pc < 0x800E78B8 {
            if v_pc >= 0x800E70B4 && v_pc <= 0x800E71E4 { f_800e70b4(p); return; }
            if v_pc >= 0x800E7208 && v_pc <= 0x800E734C { f_800e7208(p); return; }
            if v_pc >= 0x800E7380 && v_pc <= 0x800E74FC { f_800e7380(p); return; }
            if v_pc >= 0x800E7510 && v_pc <= 0x800E76F4 { f_800e7510(p); return; }
            if v_pc >= 0x800E76FC && v_pc <= 0x800E7890 { f_800e76fc(p); return; }
        } else {
            if v_pc >= 0x800E78B8 && v_pc <= 0x800E7A50 { f_800e78b8(p); return; }
            if v_pc >= 0x800E7A60 && v_pc <= 0x800E7C58 { f_800e7a60(p); return; }
            if v_pc >= 0x800E7C70 && v_pc <= 0x800E7E44 { f_800e7c70(p); return; }
            if v_pc >= 0x800E7E58 && v_pc <= 0x800E7FF0 { f_800e7e58(p); return; }
            if v_pc >= 0x800E7FF8 && v_pc <= 0x800E7FFC { f_800e7ff8(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800e603c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E603C => {
                cyc += 7;
                p.r[18] = p.r[4].wrapping_add(0x000005A4);
                p.r[30] = p.r[4].wrapping_add(0x0000009C);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001C6)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000006DC);
                p.r[22] = p.r[4].wrapping_add(0x0000014C);
                p.r[21] = p.r[4].wrapping_add(0x000007C4);
                cur_pc = 0x800E6070;
            }
            0x800E6058 => {
                cyc += 6;
                p.r[18] = p.r[4].wrapping_add(0x000005E4);
                p.r[30] = p.r[4].wrapping_add(0x0000006C);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000576)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x0000071C);
                p.r[22] = p.r[4].wrapping_add(0x000004FC);
                p.r[21] = p.r[4].wrapping_add(0x00000804);
                cur_pc = 0x800E6070;
            }
            0x800E6070 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E60E0 } else { 0x800E6088 };
            }
            0x800E6088 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x800E60E0 } else { 0x800E6098 };
            }
            0x800E6098 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[8] != p.r[2];
                cur_pc = if b_taken { 0x800E60E0 } else { 0x800E60A8 };
            }
            0x800E60A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000027)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E60E0 } else { 0x800E60B8 };
            }
            0x800E60B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000028)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E60E0 } else { 0x800E60C8 };
            }
            0x800E60C8 => {
                cyc += 6;
                p.w8(p.r[30].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[30].wrapping_add(0x0000000B), 0u32 as u8);
                p.w16(p.r[18].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000072), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000102), 0u32 as u16);
                cur_pc = 0x800E60E0;
            }
            0x800E60E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6B44; return; }
                cur_pc = 0x800E60F0;
            }
            0x800E60F0 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[8] != p.r[2];
                cur_pc = if b_taken { 0x800E6180 } else { 0x800E6100 };
            }
            0x800E6100 => {
                cyc += 2;
                p.r[31] = 0x800E6108;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6108 => {
                cyc += 2;
                p.r[31] = 0x800E6110;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6110 => {
                cyc += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x000001C0;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E612C } else { 0x800E6128 };
            }
            0x800E6128 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6128); return;
            }
            0x800E612C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E6144 } else { 0x800E6138 };
            }
            0x800E6138 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E6144 } else { 0x800E6140 };
            }
            0x800E6140 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6140); return;
            }
            0x800E6144 => {
                cyc += 15;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = 0x55550000;
                p.r[8] = p.lo;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[8] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = 0x00000001;
                p.w8(p.r[30].wrapping_add(0x00000027), p.r[3] as u8);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[17] = p.r[8].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800E62B8; return;
            }
            0x800E6180 => {
                cyc += 3;
                p.w8(p.r[30].wrapping_add(0x00000027), 0u32 as u8);
                p.r[31] = 0x800E618C;
                p.r[20] = 0x00000060;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E618C => {
                cyc += 2;
                p.r[31] = 0x800E6194;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6194 => {
                cyc += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x00000120;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E61B0 } else { 0x800E61AC };
            }
            0x800E61AC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E61AC); return;
            }
            0x800E61B0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E61C8; return; }
                cur_pc = 0x800E61BC;
            }
            0x800E61BC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800E61C8 } else { 0x800E61C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e61c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E61C4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E61C4); return;
            }
            0x800E61C8 => {
                cyc += 17;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0x00000064;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[31] = 0x800E620C;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E620C => {
                cyc += 2;
                p.r[31] = 0x800E6214;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6214 => {
                cyc += 5;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.op_div(p.r[20], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E622C } else { 0x800E6228 };
            }
            0x800E6228 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6228); return;
            }
            0x800E622C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E6244 } else { 0x800E6238 };
            }
            0x800E6238 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[1];
                cur_pc = if b_taken { 0x800E6244 } else { 0x800E6240 };
            }
            0x800E6240 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6240); return;
            }
            0x800E6244 => {
                cyc += 8;
                p.r[16] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E62B8 } else { 0x800E6264 };
            }
            0x800E6264 => {
                cyc += 2;
                p.r[31] = 0x800E626C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E626C => {
                cyc += 2;
                p.r[31] = 0x800E6274;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6274 => {
                cyc += 5;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.op_div(p.r[20], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E628C } else { 0x800E6288 };
            }
            0x800E6288 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6288); return;
            }
            0x800E628C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E62A4 } else { 0x800E6298 };
            }
            0x800E6298 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[1];
                cur_pc = if b_taken { 0x800E62A4 } else { 0x800E62A0 };
            }
            0x800E62A0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E62A0); return;
            }
            0x800E62A4 => {
                cyc += 5;
                p.r[16] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[2]);
                p.r[17] = p.lo;
                cur_pc = 0x800E62B8;
            }
            0x800E62B8 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if p.r[8] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6538; return; }
                cur_pc = 0x800E62CC;
            }
            0x800E62CC => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB40));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E62E4 => {
                cyc += 7;
                p.r[2] = 0x55550000;
                p.r[2] = 0x55555556;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = ((p.r[17] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[17] = p.r[8].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800E6538; return;
            }
            0x800E6300 => {
                cyc += 2;
                p.r[31] = 0x800E6308;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6308 => {
                cyc += 2;
                p.r[31] = 0x800E6310;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6310 => {
                cyc += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x00000060;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E632C; return; }
                cur_pc = 0x800E6328;
            }
            0x800E6328 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6328); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e632c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E632C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E6344 } else { 0x800E6338 };
            }
            0x800E6338 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E6344 } else { 0x800E6340 };
            }
            0x800E6340 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6340); return;
            }
            0x800E6344 => {
                cyc += 9;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[3] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x800E6538; return;
            }
            0x800E6368 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[30].wrapping_add(0x00000027), p.r[2] as u8);
                p.r[17] = p.r[17] << 1;
                p.cycles = cyc; p.pc = 0x800E6538; return;
            }
            0x800E6378 => {
                cyc += 4;
                p.r[2] = p.r[17] >> 31;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = 0x800E6388;
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800E6388 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E63F0 } else { 0x800E6394 };
            }
            0x800E6394 => {
                cyc += 2;
                p.r[31] = 0x800E639C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E639C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E63BC } else { 0x800E63B8 };
            }
            0x800E63B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E63B8); return;
            }
            0x800E63BC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E63D4 } else { 0x800E63C8 };
            }
            0x800E63C8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E63D4 } else { 0x800E63D0 };
            }
            0x800E63D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E63D0); return;
            }
            0x800E63D4 => {
                cyc += 7;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[19], p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800E6538; return;
            }
            0x800E63F0 => {
                cyc += 2;
                p.r[31] = 0x800E63F8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E63F8 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E641C } else { 0x800E6418 };
            }
            0x800E6418 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6418); return;
            }
            0x800E641C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E6434 } else { 0x800E6428 };
            }
            0x800E6428 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E6434 } else { 0x800E6430 };
            }
            0x800E6430 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6430); return;
            }
            0x800E6434 => {
                cyc += 6;
                p.r[3] = p.hi;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19], p.r[4] as u16);
                p.cycles = cyc; p.pc = 0x800E6538; return;
            }
            0x800E644C => {
                cyc += 2;
                p.r[31] = 0x800E6454;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6454 => {
                cyc += 2;
                p.r[31] = 0x800E645C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E645C => {
                cyc += 4;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x00000060;
                p.cycles = cyc; p.pc = 0x800E64F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e646c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E646C => {
                cyc += 2;
                p.r[31] = 0x800E6474;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6474 => {
                cyc += 2;
                p.r[31] = 0x800E647C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E647C => {
                cyc += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x00000120;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E6498 } else { 0x800E6494 };
            }
            0x800E6494 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6494); return;
            }
            0x800E6498 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E64B0 } else { 0x800E64A4 };
            }
            0x800E64A4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E64B0 } else { 0x800E64AC };
            }
            0x800E64AC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E64AC); return;
            }
            0x800E64B0 => {
                cyc += 11;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800E6538;
            }
            0x800E64DC => {
                cyc += 2;
                p.r[31] = 0x800E64E4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E64E4 => {
                cyc += 2;
                p.r[31] = 0x800E64EC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E64EC => {
                cyc += 3;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0x00000120;
                cur_pc = 0x800E64F8;
            }
            0x800E64F8 => {
                cyc += 3;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E6508 } else { 0x800E6504 };
            }
            0x800E6504 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6504); return;
            }
            0x800E6508 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E6520 } else { 0x800E6514 };
            }
            0x800E6514 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E6520 } else { 0x800E651C };
            }
            0x800E651C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E651C); return;
            }
            0x800E6520 => {
                cyc += 6;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.r[17] = p.r[8] << 1;
                cur_pc = 0x800E6538;
            }
            0x800E6538 => {
                cyc += 20;
                p.w16(p.r[18].wrapping_add(0x0000002C), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x00000074), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000BC), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x00000104), p.r[17] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                p.w16(p.r[18].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.w16(p.r[18].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000EC));
                                p.w16(p.r[18].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000134));
                                p.w16(p.r[18].wrapping_add(0x0000011A), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = 0x00000007;
                let b_taken = p.r[8] == p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x800E659C } else { 0x800E6588 };
            }
            0x800E6588 => {
                cyc += 2;
                let b_taken = p.r[8] == p.r[2];
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFF4);
                cur_pc = if b_taken { 0x800E659C } else { 0x800E6590 };
            }
            0x800E6590 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6684; return; }
                cur_pc = 0x800E659C;
            }
            0x800E659C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800E65B4 } else { 0x800E65B0 };
            }
            0x800E65B0 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x800E65B4;
            }
            0x800E65B4 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[31] = 0x800E65DC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E65DC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E6634 } else { 0x800E65E8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e65e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E65E8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[31] = 0x800E6600;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E6600 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6678 } else { 0x800E660C };
            }
            0x800E660C => {
                cyc += 10;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                cur_pc = 0x800E6678;
            }
            0x800E6634 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[31] = 0x800E664C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E664C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6678 } else { 0x800E6658 };
            }
            0x800E6658 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000002A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                cur_pc = 0x800E6678;
            }
            0x800E6678 => {
                cyc += 3;
                p.w32(p.r[21], 0u32);
                p.r[3] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E6984; return;
            }
            0x800E6684 => {
                cyc += 2;
                p.r[31] = 0x800E668C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E668C => {
                cyc += 4;
                p.r[3] = p.r[2] & 0x7;
                p.r[2] = if p.r[3] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x800E66B4 } else { 0x800E669C };
            }
            0x800E669C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB78));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E66B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000002A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6968; return; }
                cur_pc = 0x800E66D0;
            }
            0x800E66D0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                p.cycles = cyc; p.pc = 0x800E6938; return;
            }
            0x800E66DC => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E673C } else { 0x800E6708 };
            }
            0x800E6708 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFEAB);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[4] as u16);
                cur_pc = 0x800E673C;
            }
            0x800E673C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E675C } else { 0x800E6758 };
            }
            0x800E6758 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800E675C;
            }
            0x800E675C => {
                cyc += 2;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = 0x800E697C; return;
            }
            0x800E6764 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E67BC } else { 0x800E6780 };
            }
            0x800E6780 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000200);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E67AC } else { 0x800E67A8 };
            }
            0x800E67A8 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x800E67AC;
            }
            0x800E67AC => {
                cyc += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800E67BC;
            }
            0x800E67BC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800E697C; return;
            }
            0x800E67D0 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6830; return; }
                cur_pc = 0x800E67FC;
            }
            0x800E67FC => {
                cyc += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[4] as u16);
                p.cycles = cyc; p.pc = 0x800E6830; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6830(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E6830 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                cur_pc = 0x800E697C;
            }
            0x800E6844 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF7);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E689C } else { 0x800E6860 };
            }
            0x800E6860 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000600);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E688C } else { 0x800E6888 };
            }
            0x800E6888 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x800E688C;
            }
            0x800E688C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800E689C;
            }
            0x800E689C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800E697C;
            }
            0x800E68B0 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E68EC } else { 0x800E68DC };
            }
            0x800E68DC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000155);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                cur_pc = 0x800E68EC;
            }
            0x800E68EC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E6908 } else { 0x800E6904 };
            }
            0x800E6904 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800E6908;
            }
            0x800E6908 => {
                cyc += 2;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x800E697C;
            }
            0x800E6910 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E6968 } else { 0x800E692C };
            }
            0x800E692C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFA00);
                cur_pc = 0x800E6938;
            }
            0x800E6938 => {
                cyc += 7;
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E6958 } else { 0x800E6954 };
            }
            0x800E6954 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x800E6958;
            }
            0x800E6958 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800E6968;
            }
            0x800E6968 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E697C;
            }
            0x800E697C => {
                cyc += 2;
                p.w32(p.r[21], p.r[2]);
                p.r[3] = 0x00000001;
                cur_pc = 0x800E6984;
            }
            0x800E6984 => {
                cyc += 12;
                p.w8(p.r[18].wrapping_add(0x00000019), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000061), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000A9), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F1), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x0000001B), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000063), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000AB), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F3), p.r[3] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E69D0 } else { 0x800E69B4 };
            }
            0x800E69B4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000024), p.r[2] as u16);
                cur_pc = 0x800E69D0;
            }
            0x800E69D0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E69FC } else { 0x800E69E0 };
            }
            0x800E69E0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000076), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000006A)) as u32;
                                p.w16(p.r[18].wrapping_add(0x0000006C), p.r[2] as u16);
                cur_pc = 0x800E69FC;
            }
            0x800E69FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E6A28; return; }
                cur_pc = 0x800E6A0C;
            }
            0x800E6A0C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x000000BE), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000B2)) as u32;
                                p.w16(p.r[18].wrapping_add(0x000000B4), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800E6A28; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6a28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E6A28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E6A54 } else { 0x800E6A38 };
            }
            0x800E6A38 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000106), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000FA)) as u32;
                                p.w16(p.r[18].wrapping_add(0x000000FC), p.r[2] as u16);
                cur_pc = 0x800E6A54;
            }
            0x800E6A54 => {
                cyc += 11;
                p.w8(p.r[18].wrapping_add(0x00000018), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000060), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000A8), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F0), p.r[3] as u8);
                p.w8(p.r[30].wrapping_add(0x0000000B), p.r[3] as u8);
                p.w8(p.r[30].wrapping_add(0x00000001), p.r[3] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if p.r[8] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 2;
                cur_pc = if b_taken { 0x800E6AFC } else { 0x800E6A80 };
            }
            0x800E6A80 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB98));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E6A98 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[21]);
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.w32(p.r[21], p.r[2]);
                cur_pc = 0x800E6AFC;
            }
            0x800E6AC0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[21]);
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[21], p.r[2]);
                cur_pc = 0x800E6AFC;
            }
            0x800E6AE0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[21]);
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[21], p.r[2]);
                cur_pc = 0x800E6AFC;
            }
            0x800E6AF8 => {
                cyc += 1;
                p.w32(p.r[21], 0u32);
                cur_pc = 0x800E6AFC;
            }
            0x800E6AFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E6B44 } else { 0x800E6B0C };
            }
            0x800E6B0C => {
                cyc += 4;
                p.w32(p.r[21], 0u32);
                p.w8(p.r[30].wrapping_add(0x00000001), 0u32 as u8);
                p.r[31] = 0x800E6B1C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E6B1C => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800E6B3C } else { 0x800E6B28 };
            }
            0x800E6B28 => {
                cyc += 2;
                p.r[31] = 0x800E6B30;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E6B30 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E6B44 } else { 0x800E6B3C };
            }
            0x800E6B3C => {
                cyc += 2;
                p.w16(p.r[19].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), 0u32 as u16);
                cur_pc = 0x800E6B44;
            }
            0x800E6B44 => {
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
            0x800E6B78 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800E6BB0 } else { 0x800E6B9C };
            }
            0x800E6B9C => {
                cyc += 5;
                p.r[16] = p.r[4].wrapping_add(0x000005A4);
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x0000009C);
                p.r[19] = p.r[4].wrapping_add(0x000007C4);
                cur_pc = 0x800E6BC0;
            }
            0x800E6BB0 => {
                cyc += 4;
                p.r[16] = p.r[4].wrapping_add(0x000005E4);
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x0000006C);
                p.r[19] = p.r[4].wrapping_add(0x00000804);
                cur_pc = 0x800E6BC0;
            }
            0x800E6BC0 => {
                cyc += 6;
                p.r[20] = p.r8(p.r[17].wrapping_add(0x0000000F)) as u32;
                p.w8(p.r[17].wrapping_add(0x0000000F), 0u32 as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800E6BE8 } else { 0x800E6BD8 };
            }
            0x800E6BD8 => {
                cyc += 2;
                p.r[31] = 0x800E6BE0;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E6CF8; return;
            }
            0x800E6BE0 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                cur_pc = 0x800E6BE8;
            }
            0x800E6BE8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000063)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                if b_taken { p.cycles = cyc; p.pc = 0x800E6C08; return; }
                cur_pc = 0x800E6BF8;
            }
            0x800E6BF8 => {
                cyc += 2;
                p.r[31] = 0x800E6C00;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E6CF8; return;
            }
            0x800E6C00 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E6C08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6c08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E6C08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000AB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                cur_pc = if b_taken { 0x800E6C28 } else { 0x800E6C18 };
            }
            0x800E6C18 => {
                cyc += 2;
                p.r[31] = 0x800E6C20;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E6CF8; return;
            }
            0x800E6C20 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                cur_pc = 0x800E6C28;
            }
            0x800E6C28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                cur_pc = if b_taken { 0x800E6C48 } else { 0x800E6C38 };
            }
            0x800E6C38 => {
                cyc += 2;
                p.r[31] = 0x800E6C40;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E6CF8; return;
            }
            0x800E6C40 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                cur_pc = 0x800E6C48;
            }
            0x800E6C48 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6CCC } else { 0x800E6C58 };
            }
            0x800E6C58 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E6C84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E6C84 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E6C98 } else { 0x800E6C94 };
            }
            0x800E6C94 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E6C98;
            }
            0x800E6C98 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6CD4 } else { 0x800E6CA4 };
            }
            0x800E6CA4 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                cur_pc = if b_taken { 0x800E6CD4 } else { 0x800E6CAC };
            }
            0x800E6CAC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000027)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x800E6CD4 } else { 0x800E6CBC };
            }
            0x800E6CBC => {
                cyc += 2;
                p.r[31] = 0x800E6CC4;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800E6CC4 => {
                cyc += 2;
                cur_pc = 0x800E6CD4;
            }
            0x800E6CCC => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000028), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000027), 0u32 as u8);
                cur_pc = 0x800E6CD4;
            }
            0x800E6CD4 => {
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
            0x800E6CF8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E6D0C } else { 0x800E6D08 };
            }
            0x800E6D08 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                cur_pc = 0x800E6D0C;
            }
            0x800E6D0C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E6D14 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.r[17] = p.r[4];
                p.r[8] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.r[21] = p.r[5];
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w8(p.r[29].wrapping_add(0x00000020), p.r[8] as u8);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[7] as u8);
                cur_pc = if b_taken { 0x800E6D7C } else { 0x800E6D5C };
            }
            0x800E6D5C => {
                cyc += 8;
                p.r[23] = p.r[17].wrapping_add(0x0000009C);
                p.r[19] = p.r[17].wrapping_add(0x0000014C);
                p.r[20] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x000006DC);
                p.r[30] = p.r[17].wrapping_add(0x000005A4);
                p.r[4] = p.r[17].wrapping_add(0x000007C8);
                cur_pc = 0x800E6D98;
            }
            0x800E6D7C => {
                cyc += 7;
                p.r[23] = p.r[17].wrapping_add(0x0000006C);
                p.r[19] = p.r[17].wrapping_add(0x000004FC);
                p.r[20] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                p.r[30] = p.r[17].wrapping_add(0x000005E4);
                p.r[4] = p.r[17].wrapping_add(0x00000808);
                cur_pc = 0x800E6D98;
            }
            0x800E6D98 => {
                cyc += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E6DD4 } else { 0x800E6DB4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6db4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E6DB4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[9] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[22] = p.r[6].wrapping_add(0x0000009C);
                p.r[18] = p.r[6].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[9]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x000005A4);
                cur_pc = 0x800E6DF0;
            }
            0x800E6DD4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[6].wrapping_add(0x00000030));
                p.r[22] = p.r[6].wrapping_add(0x0000006C);
                p.r[18] = p.r[6].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[8]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x000005E4);
                cur_pc = 0x800E6DF0;
            }
            0x800E6DF0 => {
                cyc += 11;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E734C; return; }
                cur_pc = 0x800E6E1C;
            }
            0x800E6E1C => {
                cyc += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x800E6E54 } else { 0x800E6E28 };
            }
            0x800E6E28 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x800E6ED8 } else { 0x800E6E30 };
            }
            0x800E6E30 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E734C; return; }
                cur_pc = 0x800E6E44;
            }
            0x800E6E44 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x800E6E54;
            }
            0x800E6E54 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x800E6ED8 } else { 0x800E6E60 };
            }
            0x800E6E60 => {
                cyc += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000025;
                cur_pc = if b_taken { 0x800E6E7C } else { 0x800E6E6C };
            }
            0x800E6E6C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6E88 } else { 0x800E6E7C };
            }
            0x800E6E7C => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800E6ECC;
            }
            0x800E6E88 => {
                cyc += 2;
                p.r[31] = 0x800E6E90;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800E6E90 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800E6EA8 } else { 0x800E6E98 };
            }
            0x800E6E98 => {
                cyc += 2;
                p.r[31] = 0x800E6EA0;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800E6EA0 => {
                cyc += 2;
                cur_pc = 0x800E6EB0;
            }
            0x800E6EA8 => {
                cyc += 2;
                p.r[31] = 0x800E6EB0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800E6EB0 => {
                cyc += 2;
                p.r[31] = 0x800E6EB8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E6EB8 => {
                cyc += 2;
                p.r[31] = 0x800E6EC0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E6EC0 => {
                cyc += 3;
                p.r[4] = 0x00000025;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800E6ECC;
            }
            0x800E6ECC => {
                cyc += 2;
                p.r[31] = 0x800E6ED4;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800E6ED4 => {
                cyc += 1;
                p.r[2] = 0x000000F0;
                cur_pc = 0x800E6ED8;
            }
            0x800E6ED8 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E6F0C; return; }
                cur_pc = 0x800E6EE0;
            }
            0x800E6EE0 => {
                cyc += 9;
                p.r[5] = p.r[21] & 0xFF;
                p.r[6] = 0x00000008;
                p.r[7] = 0x00000000;
                p.r[16] = 0x00000001;
                p.r[2] = 0x0000001E;
                p.w8(p.r[22].wrapping_add(0x0000000D), p.r[16] as u8);
                p.w16(p.r[18].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[31] = 0x800E6F04;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E6F04 => {
                cyc += 2;
                p.w8(p.r[29].wrapping_add(0x00000020), 0u32 as u8);
                p.w8(p.r[22].wrapping_add(0x00000015), p.r[16] as u8);
                p.cycles = cyc; p.pc = 0x800E6F0C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6f0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E6F0C => {
                cyc += 14;
                p.r[2] = 0x00000001;
                p.w8(p.r[23].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.w32(p.r[19].wrapping_add(0x00000098), p.r[9]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000050)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000004E)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E6F50 } else { 0x800E6F44 };
            }
            0x800E6F44 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000004E)) as u32;
                cur_pc = 0x800E6F54;
            }
            0x800E6F50 => {
                cyc += 1;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000050)) as u32;
                cur_pc = 0x800E6F54;
            }
            0x800E6F54 => {
                cyc += 24;
                                p.w16(p.r[19].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000030), p.r[4] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.w16(p.r[19].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 105 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000068;
                cur_pc = if b_taken { 0x800E6FB8 } else { 0x800E6FB4 };
            }
            0x800E6FB4 => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000032), p.r[2] as u16);
                cur_pc = 0x800E6FB8;
            }
            0x800E6FB8 => {
                cyc += 2;
                p.r[31] = 0x800E6FC0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E6FC0 => {
                cyc += 2;
                p.r[31] = 0x800E6FC8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E6FC8 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E6FE8 } else { 0x800E6FE4 };
            }
            0x800E6FE4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6FE4); return;
            }
            0x800E6FE8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7000 } else { 0x800E6FF4 };
            }
            0x800E6FF4 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E7000 } else { 0x800E6FFC };
            }
            0x800E6FFC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E6FFC); return;
            }
            0x800E7000 => {
                cyc += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[30].wrapping_add(0x00000036), p.r[8] as u16);
                p.r[31] = 0x800E7020;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7020 => {
                cyc += 2;
                p.r[31] = 0x800E7028;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E7028 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E7048 } else { 0x800E7044 };
            }
            0x800E7044 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7044); return;
            }
            0x800E7048 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7060 } else { 0x800E7054 };
            }
            0x800E7054 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E7060 } else { 0x800E705C };
            }
            0x800E705C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E705C); return;
            }
            0x800E7060 => {
                cyc += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[9] = p.lo;
                p.w16(p.r[30].wrapping_add(0x0000007E), p.r[9] as u16);
                p.r[31] = 0x800E7080;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7080 => {
                cyc += 2;
                p.r[31] = 0x800E7088;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E7088 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E70A8 } else { 0x800E70A4 };
            }
            0x800E70A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E70A4); return;
            }
            0x800E70A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800E70C0 } else { 0x800E70B4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e70b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E70B4 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E70C0 } else { 0x800E70BC };
            }
            0x800E70BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E70BC); return;
            }
            0x800E70C0 => {
                cyc += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[30].wrapping_add(0x000000C6), p.r[8] as u16);
                p.r[31] = 0x800E70E0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E70E0 => {
                cyc += 2;
                p.r[31] = 0x800E70E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E70E8 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E7108 } else { 0x800E7104 };
            }
            0x800E7104 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7104); return;
            }
            0x800E7108 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7120 } else { 0x800E7114 };
            }
            0x800E7114 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E7120 } else { 0x800E711C };
            }
            0x800E711C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E711C); return;
            }
            0x800E7120 => {
                cyc += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[9] = p.lo;
                p.w16(p.r[30].wrapping_add(0x0000010E), p.r[9] as u16);
                p.r[31] = 0x800E7140;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7140 => {
                cyc += 2;
                p.r[31] = 0x800E7148;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E7148 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E7168 } else { 0x800E7164 };
            }
            0x800E7164 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7164); return;
            }
            0x800E7168 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7180 } else { 0x800E7174 };
            }
            0x800E7174 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E7180 } else { 0x800E717C };
            }
            0x800E717C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E717C); return;
            }
            0x800E7180 => {
                cyc += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x00000036), p.r[9] as u16);
                p.r[31] = 0x800E71A4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E71A4 => {
                cyc += 2;
                p.r[31] = 0x800E71AC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E71AC => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E71CC } else { 0x800E71C8 };
            }
            0x800E71C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E71C8); return;
            }
            0x800E71CC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E71E4 } else { 0x800E71D8 };
            }
            0x800E71D8 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E71E4 } else { 0x800E71E0 };
            }
            0x800E71E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E71E0); return;
            }
            0x800E71E4 => {
                cyc += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x0000007E), p.r[9] as u16);
                p.r[31] = 0x800E7208;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7208(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7208 => {
                cyc += 2;
                p.r[31] = 0x800E7210;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E7210 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E7230 } else { 0x800E722C };
            }
            0x800E722C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E722C); return;
            }
            0x800E7230 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7248 } else { 0x800E723C };
            }
            0x800E723C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E7248 } else { 0x800E7244 };
            }
            0x800E7244 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7244); return;
            }
            0x800E7248 => {
                cyc += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x000000C6), p.r[9] as u16);
                p.r[31] = 0x800E726C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E726C => {
                cyc += 2;
                p.r[31] = 0x800E7274;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E7274 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E7294 } else { 0x800E7290 };
            }
            0x800E7290 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7290); return;
            }
            0x800E7294 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E72AC } else { 0x800E72A0 };
            }
            0x800E72A0 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E72AC } else { 0x800E72A8 };
            }
            0x800E72A8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E72A8); return;
            }
            0x800E72AC => {
                cyc += 11;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x0000010E), p.r[9] as u16);
                p.r[31] = 0x800E72D8;
                p.cycles = cyc; p.pc = 0x8011EB78; return;
            }
            0x800E72D8 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E730C } else { 0x800E72EC };
            }
            0x800E72EC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[31] = 0x800E72F8;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800E72F8 => {
                cyc += 2;
                p.r[31] = 0x800E7300;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8010B59C; return;
            }
            0x800E7300 => {
                cyc += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                cur_pc = 0x800E732C;
            }
            0x800E730C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[31] = 0x800E7318;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800E7318 => {
                cyc += 2;
                p.r[31] = 0x800E7320;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8010B59C; return;
            }
            0x800E7320 => {
                cyc += 3;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                cur_pc = 0x800E732C;
            }
            0x800E732C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = p.r[2];
                p.r[6] = p.r[17];
                p.r[31] = 0x800E7340;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800E7340 => {
                cyc += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[8];
                cur_pc = 0x800E734C;
            }
            0x800E734C => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7380(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7380 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = if p.r[17] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                cur_pc = if b_taken { 0x800E73A4 } else { 0x800E73A0 };
            }
            0x800E73A0 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000110), p.r[17]);
                cur_pc = 0x800E73A4;
            }
            0x800E73A4 => {
                cyc += 3;
                p.r[2] = if p.r[17] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800E73E4 } else { 0x800E73B0 };
            }
            0x800E73B0 => {
                cyc += 12;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E73E0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011D388; return;
            }
            0x800E73E0 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800E73E4;
            }
            0x800E73E4 => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if p.r[17] < 0x00000004 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E747C } else { 0x800E73F0 };
            }
            0x800E73F0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800E7408 } else { 0x800E73F8 };
            }
            0x800E73F8 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800E7424 } else { 0x800E7400 };
            }
            0x800E7400 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E7578; return;
            }
            0x800E7408 => {
                cyc += 3;
                p.r[2] = 0x00000004;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7510; return; }
                cur_pc = 0x800E7414;
            }
            0x800E7414 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                cur_pc = if b_taken { 0x800E74CC } else { 0x800E741C };
            }
            0x800E741C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E7578; return;
            }
            0x800E7424 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E74BC } else { 0x800E742C };
            }
            0x800E742C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x800E74BC } else { 0x800E743C };
            }
            0x800E743C => {
                cyc += 16;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                cur_pc = 0x800E74BC;
            }
            0x800E747C => {
                cyc += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E74BC } else { 0x800E7488 };
            }
            0x800E7488 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x800E74BC } else { 0x800E7498 };
            }
            0x800E7498 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x800E74BC;
            }
            0x800E74BC => {
                cyc += 2;
                p.r[31] = 0x800E74C4;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D1B94; return;
            }
            0x800E74C4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E75B0; return;
            }
            0x800E74CC => {
                cyc += 2;
                p.r[31] = 0x800E74D4;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x800E74D4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000073C));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800E74E8;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x800E74E8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000740));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x800E74FC;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x800E74FC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000744));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E75B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7510(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7510 => {
                cyc += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7550 } else { 0x800E751C };
            }
            0x800E751C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x800E7550 } else { 0x800E752C };
            }
            0x800E752C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x800E7550;
            }
            0x800E7550 => {
                cyc += 2;
                p.r[31] = 0x800E7558;
                p.cycles = cyc; p.pc = 0x800D1C00; return;
            }
            0x800E7558 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7568 } else { 0x800E7560 };
            }
            0x800E7560 => {
                cyc += 2;
                p.r[31] = 0x800E7568;
                p.cycles = cyc; p.pc = 0x800D1BB8; return;
            }
            0x800E7568 => {
                cyc += 2;
                p.r[31] = 0x800E7570;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D1B94; return;
            }
            0x800E7570 => {
                cyc += 2;
                cur_pc = 0x800E75B0;
            }
            0x800E7578 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                cur_pc = 0x800E75B0;
            }
            0x800E75B0 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16]) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E75C4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156528; return;
            }
            0x800E75C4 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16]) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E75D8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801564D8; return;
            }
            0x800E75D8 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x0000010C), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E75F4 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r[5];
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                cur_pc = if b_taken { 0x800E764C } else { 0x800E7630 };
            }
            0x800E7630 => {
                cyc += 7;
                p.r[19] = p.r[18].wrapping_add(0x0000014C);
                p.r[16] = p.r[18].wrapping_add(0x000006DC);
                p.r[20] = p.r[18].wrapping_add(0x0000009C);
                p.r[30] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x000007C8);
                p.r[23] = 0x00000001;
                cur_pc = 0x800E76F4;
            }
            0x800E764C => {
                cyc += 8;
                p.r[30] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[18].wrapping_add(0x000004FC);
                p.r[16] = p.r[18].wrapping_add(0x0000071C);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E766C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E766C => {
                cyc += 5;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x0000006C);
                p.r[22] = p.r[18].wrapping_add(0x00000808);
                let b_taken = p.r[3] == 0u32;
                p.r[17] = p.r[18];
                cur_pc = if b_taken { 0x800E7688 } else { 0x800E7680 };
            }
            0x800E7680 => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = 0x800E768C;
            }
            0x800E7688 => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x0000071C);
                cur_pc = 0x800E768C;
            }
            0x800E768C => {
                cyc += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E76C4;
                p.r[4] = p.r[5].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E76C4 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E76E8 } else { 0x800E76DC };
            }
            0x800E76DC => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000034), p.r[2] as u8);
                cur_pc = 0x800E76EC;
            }
            0x800E76E8 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000034), 0u32 as u8);
                cur_pc = 0x800E76EC;
            }
            0x800E76EC => {
                cyc += 2;
                p.r[23] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r[21] & 0xFF;
                cur_pc = 0x800E76F4;
            }
            0x800E76F4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E7770 } else { 0x800E76FC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e76fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E76FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E776C } else { 0x800E770C };
            }
            0x800E770C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E776C } else { 0x800E771C };
            }
            0x800E771C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E776C } else { 0x800E772C };
            }
            0x800E772C => {
                cyc += 12;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0x00000001;
                p.r[31] = 0x800E775C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80111DEC; return;
            }
            0x800E775C => {
                cyc += 4;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000044));
                p.r[2] = 0x000001F4;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800E776C;
            }
            0x800E776C => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000022), 0u32 as u16);
                cur_pc = 0x800E7770;
            }
            0x800E7770 => {
                cyc += 2;
                p.r[31] = 0x800E7778;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7778 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E77E4 } else { 0x800E7784 };
            }
            0x800E7784 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800E77E4 } else { 0x800E7794 };
            }
            0x800E7794 => {
                cyc += 4;
                p.r[5] = 0x00000333;
                p.r[6] = 0x00000333;
                p.r[31] = 0x800E77A4;
                p.r[7] = 0x00000333;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800E77A4 => {
                cyc += 7;
                p.r[17] = p.r[2];
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800E77C0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E77C0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E77DC } else { 0x800E77CC };
            }
            0x800E77CC => {
                cyc += 2;
                p.r[31] = 0x800E77D4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x800E77D4 => {
                cyc += 2;
                cur_pc = 0x800E77E4;
            }
            0x800E77DC => {
                cyc += 2;
                p.r[31] = 0x800E77E4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x800E77E4 => {
                cyc += 2;
                p.r[31] = 0x800E77EC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E77EC => {
                cyc += 9;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[3] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7BB0; return; }
                cur_pc = 0x800E7810;
            }
            0x800E7810 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E787C } else { 0x800E7820 };
            }
            0x800E7820 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1023 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E78F8; return; }
                cur_pc = 0x800E7834;
            }
            0x800E7834 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800E7860 } else { 0x800E785C };
            }
            0x800E785C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                cur_pc = 0x800E7860;
            }
            0x800E7860 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800E78D0; return;
            }
            0x800E787C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E78F8; return; }
                cur_pc = 0x800E7890;
            }
            0x800E7890 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E78BC } else { 0x800E78B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e78b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E78B8 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                cur_pc = 0x800E78BC;
            }
            0x800E78BC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = ((p.r[4] as i32) >> 10) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                cur_pc = 0x800E78D0;
            }
            0x800E78D0 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800E78FC;
            }
            0x800E78F8 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                cur_pc = 0x800E78FC;
            }
            0x800E78FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7934 } else { 0x800E790C };
            }
            0x800E790C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7928;
            }
            0x800E7928 => {
                cyc += 3;
                p.w8(p.r[20].wrapping_add(0x00000010), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800E7EA0; return;
            }
            0x800E7934 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000003;
                cur_pc = if b_taken { 0x800E79A4 } else { 0x800E7944 };
            }
            0x800E7944 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E79A4 } else { 0x800E7954 };
            }
            0x800E7954 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E79A4 } else { 0x800E7964 };
            }
            0x800E7964 => {
                cyc += 8;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x800E7984;
                p.cycles = cyc; p.pc = 0x80111DEC; return;
            }
            0x800E7984 => {
                cyc += 8;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000044));
                p.r[2] = 0x000001F4;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800E79A4;
            }
            0x800E79A4 => {
                cyc += 8;
                p.w16(p.r[19].wrapping_add(0x00000022), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E79C4;
            }
            0x800E79C4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x0000000C;
                cur_pc = if b_taken { 0x800E79E4 } else { 0x800E79E0 };
            }
            0x800E79E0 => {
                cyc += 1;
                p.r[17] = 0x00000004;
                cur_pc = 0x800E79E4;
            }
            0x800E79E4 => {
                cyc += 2;
                p.r[31] = 0x800E79EC;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800E79EC => {
                cyc += 3;
                p.op_divu(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x800E79FC } else { 0x800E79F8 };
            }
            0x800E79F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E79F8); return;
            }
            0x800E79FC => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7A0C;
            }
            0x800E7A0C => {
                cyc += 2;
                p.r[31] = 0x800E7A14;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7A14 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7A20;
            }
            0x800E7A20 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0x00000001;
                p.w8(p.r[20].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = 0x00000007;
                let b_taken = p.r[18] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E7ADC; return; }
                cur_pc = 0x800E7A48;
            }
            0x800E7A48 => {
                cyc += 2;
                p.r[31] = 0x800E7A50;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7A50 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800E7A60;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7a60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7A60 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800E7A70;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7A70 => {
                cyc += 20;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[5]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7AC0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7AC0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800E7B94 } else { 0x800E7ACC };
            }
            0x800E7ACC => {
                cyc += 2;
                p.r[31] = 0x800E7AD4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800E7AD4 => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = 0x800E7BA0;
            }
            0x800E7ADC => {
                cyc += 2;
                p.r[31] = 0x800E7AE4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7AE4 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.r[31] = 0x800E7AF4;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7AF4 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.r[31] = 0x800E7B04;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7B04 => {
                cyc += 29;
                p.r[2] = p.r[2] & 0x20;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800E7B78;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E7B78 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800E7B94 } else { 0x800E7B84 };
            }
            0x800E7B84 => {
                cyc += 2;
                p.r[31] = 0x800E7B8C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800E7B8C => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = 0x800E7BA0;
            }
            0x800E7B94 => {
                cyc += 2;
                p.r[31] = 0x800E7B9C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800E7B9C => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = 0x800E7BA0;
            }
            0x800E7BA0 => {
                cyc += 2;
                p.r[31] = 0x800E7BA8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800E7BA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E7EA0; return;
            }
            0x800E7BB0 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                cur_pc = if b_taken { 0x800E7BD4 } else { 0x800E7BB8 };
            }
            0x800E7BB8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7C70; return; }
                cur_pc = 0x800E7BD4;
            }
            0x800E7BD4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[30];
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7BDC;
            }
            0x800E7BDC => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[18].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[31] = 0x800E7BEC;
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800E7BEC => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800E7C04;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800E7C04 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800E7C34;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800E7C34 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7C58;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800E7C58 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000044));
                                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.w8(p.r[20].wrapping_add(0x0000001A), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800E7EA0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7c70(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7C70 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -960 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                cur_pc = if b_taken { 0x800E7D08 } else { 0x800E7C8C };
            }
            0x800E7C8C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7C94;
            }
            0x800E7C94 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000026)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7CA4;
            }
            0x800E7CA4 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.r[31] = 0x800E7CD4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800E7CD4 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7CF8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800E7CF8 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[20].wrapping_add(0x00000026), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E7EA0; return;
            }
            0x800E7D08 => {
                cyc += 10;
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E7D34 } else { 0x800E7D30 };
            }
            0x800E7D30 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                cur_pc = 0x800E7D34;
            }
            0x800E7D34 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1138 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E7D9C } else { 0x800E7D5C };
            }
            0x800E7D5C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1934 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7D70;
            }
            0x800E7D70 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1536 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7D90 } else { 0x800E7D84 };
            }
            0x800E7D84 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000400;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7D90 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x000007F4;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7D9C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E7DF0 } else { 0x800E7DB0 };
            }
            0x800E7DB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7DC4;
            }
            0x800E7DC4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7DE4 } else { 0x800E7DD8 };
            }
            0x800E7DD8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7DE4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000400;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7DF0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7E44 } else { 0x800E7E04 };
            }
            0x800E7E04 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -909 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7EA0; return; }
                cur_pc = 0x800E7E18;
            }
            0x800E7E18 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -511 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E7E38 } else { 0x800E7E2C };
            }
            0x800E7E2C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7E38 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000400;
                p.cycles = cyc; p.pc = 0x800E7E94; return;
            }
            0x800E7E44 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1137 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7E58 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7e58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E7E58 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1933 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E7EA0 } else { 0x800E7E6C };
            }
            0x800E7E6C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1535 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E7E8C } else { 0x800E7E80 };
            }
            0x800E7E80 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0xFFFFFA00;
                cur_pc = 0x800E7E94;
            }
            0x800E7E8C => {
                cyc += 2;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0xFFFFF80C;
                cur_pc = 0x800E7E94;
            }
            0x800E7E94 => {
                cyc += 2;
                p.r[31] = 0x800E7E9C;
                p.r[6] = 0x00000062;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800E7E9C => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x800E7EA0;
            }
            0x800E7EA0 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E7ED4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E7EDC => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000004FF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E7F20 } else { 0x800E7F04 };
            }
            0x800E7F04 => {
                cyc += 2;
                p.r[31] = 0x800E7F0C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EF48C; return;
            }
            0x800E7F0C => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800E7F1C;
                p.cycles = cyc; p.pc = 0x800F6518; return;
            }
            0x800E7F1C => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x000004FF), 0u32 as u8);
                cur_pc = 0x800E7F20;
            }
            0x800E7F20 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[31] = 0x800E7F30;
                p.cycles = cyc; p.pc = 0x800FF878; return;
            }
            0x800E7F30 => {
                cyc += 2;
                p.r[31] = 0x800E7F38;
                p.cycles = cyc; p.pc = 0x8015532C; return;
            }
            0x800E7F38 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[4] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x800E80F0; return; }
                cur_pc = 0x800E7F50;
            }
            0x800E7F50 => {
                cyc += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E7F88 } else { 0x800E7F84 };
            }
            0x800E7F84 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7F84); return;
            }
            0x800E7F88 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E7FA0 } else { 0x800E7F94 };
            }
            0x800E7F94 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E7FA0 } else { 0x800E7F9C };
            }
            0x800E7F9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7F9C); return;
            }
            0x800E7FA0 => {
                cyc += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E7FE4 } else { 0x800E7FE0 };
            }
            0x800E7FE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E7FE0); return;
            }
            0x800E7FE4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E7FFC; return; }
                cur_pc = 0x800E7FF0;
            }
            0x800E7FF0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800E7FFC } else { 0x800E7FF8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7ff8(p: &mut Psx) {
    match p.pc {
            0x800E7FF8 => {
                p.cycles += 1;
                p.on_break(0x800E7FF8); return;
            }
            0x800E7FFC => {
                p.cycles += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000730)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E8040 } else { 0x800E803C }; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

