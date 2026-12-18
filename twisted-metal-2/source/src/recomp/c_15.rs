// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E5780 {
        if v_pc >= 0x800E4D8C && v_pc <= 0x800E4EB0 { f_800e4d8c(p); return; }
        if v_pc >= 0x800E4EBC && v_pc <= 0x800E4FB8 { f_800e4ebc(p); return; }
        if v_pc >= 0x800E4FC8 && v_pc <= 0x800E50C8 { f_800e4fc8(p); return; }
        if v_pc >= 0x800E50F0 && v_pc <= 0x800E523C { f_800e50f0(p); return; }
        if v_pc >= 0x800E5258 && v_pc <= 0x800E5358 { f_800e5258(p); return; }
        if v_pc >= 0x800E5360 && v_pc <= 0x800E5494 { f_800e5360(p); return; }
        if v_pc >= 0x800E54CC && v_pc <= 0x800E5684 { f_800e54cc(p); return; }
        if v_pc >= 0x800E569C && v_pc <= 0x800E577C { f_800e569c(p); return; }
    } else {
        if v_pc >= 0x800E5780 && v_pc <= 0x800E5948 { f_800e5780(p); return; }
        if v_pc >= 0x800E5958 && v_pc <= 0x800E5A28 { f_800e5958(p); return; }
        if v_pc >= 0x800E5A2C && v_pc <= 0x800E5B3C { f_800e5a2c(p); return; }
        if v_pc >= 0x800E5B4C && v_pc <= 0x800E5C58 { f_800e5b4c(p); return; }
        if v_pc >= 0x800E5C64 && v_pc <= 0x800E5D74 { f_800e5c64(p); return; }
        if v_pc >= 0x800E5D80 && v_pc <= 0x800E5F24 { f_800e5d80(p); return; }
        if v_pc >= 0x800E5F40 && v_pc <= 0x800E60E0 { f_800e5f40(p); return; }
        if v_pc >= 0x800E60F0 && v_pc <= 0x800E6228 { f_800e60f0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e4d8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4D8C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = p.r[20] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = if b_taken { 0x800E4DC4 } else { 0x800E4DBC };
            }
            0x800E4DBC => {
                p.cycles += 2;
                p.r[17] = p.r[19].wrapping_add(0x00000114);
                p.pc = 0x800E4DC8;
            }
            0x800E4DC4 => {
                p.cycles += 1;
                p.r[17] = p.r[19].wrapping_add(0x0000009C);
                p.pc = 0x800E4DC8;
            }
            0x800E4DC8 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[16]);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[7] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E4E00 } else { 0x800E4DE4 };
            }
            0x800E4DE4 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[16]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[18]);
                p.r[31] = 0x800E4DF4;
                p.pc = 0x80138888;
                return;
            }
            0x800E4DF4 => {
                p.cycles += 3;
                p.r[2] = !(0u32 | p.r[2]);
                p.r[2] = p.r[2] & 0x3;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800E4E00;
            }
            0x800E4E00 => {
                p.cycles += 2;
                p.r[31] = 0x800E4E08;
                p.pc = 0x80138888;
                return;
            }
            0x800E4E08 => {
                p.cycles += 17;
                p.r[3] = 0x2E8B0000;
                p.r[3] = p.r[3] | 0xA2E9;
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
                p.pc = if b_taken { 0x800E4E84 } else { 0x800E4E4C };
            }
            0x800E4E4C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB28));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800E4E64 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x71;
                p.pc = 0x800E4E88;
            }
            0x800E4E6C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x44;
                p.pc = 0x800E4E88;
            }
            0x800E4E74 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x2D;
                p.pc = 0x800E4E88;
            }
            0x800E4E7C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x16;
                p.pc = 0x800E4E88;
            }
            0x800E4E84 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x5;
                p.pc = 0x800E4E88;
            }
            0x800E4E88 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E4E98 } else { 0x800E4E90 };
            }
            0x800E4E90 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.pc = if b_taken { 0x800E4EBC } else { 0x800E4E98 };
                if b_taken { return; }
            }
            0x800E4E98 => {
                p.cycles += 2;
                p.r[31] = 0x800E4EA0;
                p.pc = 0x80138888;
                return;
            }
            0x800E4EA0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4EB0 } else { 0x800E4EAC };
            }
            0x800E4EAC => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800E4EB0;
            }
            0x800E4EB0 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[16] as u16);
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800E4EC4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4ebc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4EBC => {
                p.cycles += 2;
                p.w16(p.r[17].wrapping_add(0x00000020), 0u32 as u16);
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800E4EC4;
            }
            0x800E4EC4 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4EF4 } else { 0x800E4ED0 };
            }
            0x800E4ED0 => {
                p.cycles += 2;
                p.r[31] = 0x800E4ED8;
                p.pc = 0x80138888;
                return;
            }
            0x800E4ED8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4EE8 } else { 0x800E4EE4 };
            }
            0x800E4EE4 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800E4EE8;
            }
            0x800E4EE8 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[16] as u16);
                p.r[2] = 0u32 | 0x155;
                p.pc = 0x800E4EFC;
            }
            0x800E4EF4 => {
                p.cycles += 2;
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.r[2] = 0u32 | 0x155;
                p.pc = 0x800E4EFC;
            }
            0x800E4EFC => {
                p.cycles += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800E4F0C;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800E4F30;
                return;
            }
            0x800E4F0C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E4F30 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800E4F4C } else { 0x800E4F44 };
            }
            0x800E4F44 => {
                p.cycles += 2;
                p.r[16] = p.r[4].wrapping_add(0x00000114);
                p.pc = 0x800E4F50;
            }
            0x800E4F4C => {
                p.cycles += 1;
                p.r[16] = p.r[4].wrapping_add(0x0000009C);
                p.pc = 0x800E4F50;
            }
            0x800E4F50 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x155;
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E4FC8 } else { 0x800E4F6C };
                if b_taken { return; }
            }
            0x800E4F6C => {
                p.cycles += 2;
                p.r[31] = 0x800E4F74;
                p.pc = 0x80138888;
                return;
            }
            0x800E4F74 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E4FA0 } else { 0x800E4F9C };
            }
            0x800E4F9C => {
                p.cycles += 1;
                p.on_break(0x800E4F9C);
                return;
            }
            0x800E4FA0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E4FB8 } else { 0x800E4FAC };
            }
            0x800E4FAC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E4FB8 } else { 0x800E4FB4 };
            }
            0x800E4FB4 => {
                p.cycles += 1;
                p.on_break(0x800E4FB4);
                return;
            }
            0x800E4FB8 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800E5038;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4fc8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4FC8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E503C } else { 0x800E4FDC };
            }
            0x800E4FDC => {
                p.cycles += 2;
                p.r[31] = 0x800E4FE4;
                p.pc = 0x80138888;
                return;
            }
            0x800E4FE4 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E5010 } else { 0x800E500C };
            }
            0x800E500C => {
                p.cycles += 1;
                p.on_break(0x800E500C);
                return;
            }
            0x800E5010 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E5028 } else { 0x800E501C };
            }
            0x800E501C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E5028 } else { 0x800E5024 };
            }
            0x800E5024 => {
                p.cycles += 1;
                p.on_break(0x800E5024);
                return;
            }
            0x800E5028 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800E5038;
            }
            0x800E5038 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000028), p.r[2] as u16);
                p.pc = 0x800E503C;
            }
            0x800E503C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E50AC } else { 0x800E5050 };
            }
            0x800E5050 => {
                p.cycles += 2;
                p.r[31] = 0x800E5058;
                p.pc = 0x80138888;
                return;
            }
            0x800E5058 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E5084 } else { 0x800E5080 };
            }
            0x800E5080 => {
                p.cycles += 1;
                p.on_break(0x800E5080);
                return;
            }
            0x800E5084 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E509C } else { 0x800E5090 };
            }
            0x800E5090 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E509C } else { 0x800E5098 };
            }
            0x800E5098 => {
                p.cycles += 1;
                p.on_break(0x800E5098);
                return;
            }
            0x800E509C => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800E511C;
                return;
            }
            0x800E50AC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E5120 } else { 0x800E50C0 };
                if b_taken { return; }
            }
            0x800E50C0 => {
                p.cycles += 2;
                p.r[31] = 0x800E50C8;
                p.pc = 0x80138888;
                return;
            }
            0x800E50C8 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E50F4 } else { 0x800E50F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e50f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E50F0 => {
                p.cycles += 1;
                p.on_break(0x800E50F0);
                return;
            }
            0x800E50F4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E510C } else { 0x800E5100 };
            }
            0x800E5100 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E510C } else { 0x800E5108 };
            }
            0x800E5108 => {
                p.cycles += 1;
                p.on_break(0x800E5108);
                return;
            }
            0x800E510C => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800E511C;
            }
            0x800E511C => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                p.pc = 0x800E5120;
            }
            0x800E5120 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E5134 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800E5184 } else { 0x800E5168 };
            }
            0x800E5168 => {
                p.cycles += 7;
                p.r[16] = p.r[20].wrapping_add(0x00000114);
                p.r[21] = p.r[20].wrapping_add(0x000006DC);
                p.r[18] = p.r[20].wrapping_add(0x0000014C);
                p.r[2] = p.r[20].wrapping_add(0x0000009C);
                p.r[19] = p.r32(p.r[20].wrapping_add(0x0000008C));
                p.pc = 0x800E5198;
            }
            0x800E5184 => {
                p.cycles += 5;
                p.r[16] = p.r[20].wrapping_add(0x0000009C);
                p.r[21] = p.r[20].wrapping_add(0x0000071C);
                p.r[18] = p.r[20].wrapping_add(0x000004FC);
                p.r[2] = p.r[20].wrapping_add(0x0000006C);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5198;
            }
            0x800E5198 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E55FC } else { 0x800E51A8 };
                if b_taken { return; }
            }
            0x800E51A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E51BC } else { 0x800E51B0 };
            }
            0x800E51B0 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000064)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E51E8;
            }
            0x800E51BC => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000064)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E51E8;
            }
            0x800E51E8 => {
                p.cycles += 14;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x800E5224 } else { 0x800E5220 };
            }
            0x800E5220 => {
                p.cycles += 1;
                p.on_break(0x800E5220);
                return;
            }
            0x800E5224 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E523C } else { 0x800E5230 };
            }
            0x800E5230 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E523C } else { 0x800E5238 };
            }
            0x800E5238 => {
                p.cycles += 1;
                p.on_break(0x800E5238);
                return;
            }
            0x800E523C => {
                p.cycles += 7;
                p.r[5] = p.lo;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E525C } else { 0x800E5258 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5258(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5258 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E525C;
            }
            0x800E525C => {
                p.cycles += 8;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000C8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5280 } else { 0x800E527C };
            }
            0x800E527C => {
                p.cycles += 1;
                p.on_break(0x800E527C);
                return;
            }
            0x800E5280 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E5298 } else { 0x800E528C };
            }
            0x800E528C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E5298 } else { 0x800E5294 };
            }
            0x800E5294 => {
                p.cycles += 1;
                p.on_break(0x800E5294);
                return;
            }
            0x800E5298 => {
                p.cycles += 7;
                p.r[5] = p.lo;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E52B8 } else { 0x800E52B4 };
            }
            0x800E52B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E52B8;
            }
            0x800E52B8 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E52C4 } else { 0x800E52C0 };
            }
            0x800E52C0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E52C4;
            }
            0x800E52C4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5324 } else { 0x800E52D0 };
            }
            0x800E52D0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E52F4 } else { 0x800E52E4 };
            }
            0x800E52E4 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                p.pc = if b_taken { 0x800E52FC } else { 0x800E52EC };
            }
            0x800E52EC => {
                p.cycles += 2;
                p.pc = 0x800E5314;
            }
            0x800E52F4 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                p.pc = if b_taken { 0x800E5314 } else { 0x800E52FC };
            }
            0x800E52FC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E5324;
            }
            0x800E5314 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000074)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E5324;
            }
            0x800E5324 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0u32 | 0x5A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5338;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            0x800E5338 => {
                p.cycles += 8;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[18].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E5358;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80140E04;
                return;
            }
            0x800E5358 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E5374 } else { 0x800E5360 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5360(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5360 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5390 } else { 0x800E536C };
            }
            0x800E536C => {
                p.cycles += 2;
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E5390;
            }
            0x800E5374 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E538C } else { 0x800E5388 };
            }
            0x800E5388 => {
                p.cycles += 1;
                p.r[3] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800E538C;
            }
            0x800E538C => {
                p.cycles += 1;
                p.r[19] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800E5390;
            }
            0x800E5390 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[5] = 0u32.wrapping_sub(p.r[19]);
                p.r[6] = 0u32 | 0x5A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E53A8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            0x800E53A8 => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E55D4 } else { 0x800E53BC };
                if b_taken { return; }
            }
            0x800E53BC => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5554 } else { 0x800E53EC };
                if b_taken { return; }
            }
            0x800E53EC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000B8));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E5400 } else { 0x800E53FC };
            }
            0x800E53FC => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                p.pc = 0x800E5400;
            }
            0x800E5400 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[4] = ((p.r[3] as i32) >> 3) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E541C } else { 0x800E5418 };
            }
            0x800E5418 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E541C;
            }
            0x800E541C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5444 } else { 0x800E5428 };
            }
            0x800E5428 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[18] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x800E54EC;
                return;
            }
            0x800E5444 => {
                p.cycles += 13;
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
                p.pc = if b_taken { 0x800E547C } else { 0x800E5478 };
            }
            0x800E5478 => {
                p.cycles += 1;
                p.on_break(0x800E5478);
                return;
            }
            0x800E547C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E5494 } else { 0x800E5488 };
            }
            0x800E5488 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E5494 } else { 0x800E5490 };
            }
            0x800E5490 => {
                p.cycles += 1;
                p.on_break(0x800E5490);
                return;
            }
            0x800E5494 => {
                p.cycles += 14;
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
                p.pc = if b_taken { 0x800E54D0 } else { 0x800E54CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e54cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E54CC => {
                p.cycles += 1;
                p.on_break(0x800E54CC);
                return;
            }
            0x800E54D0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E54E8 } else { 0x800E54DC };
            }
            0x800E54DC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E54E8 } else { 0x800E54E4 };
            }
            0x800E54E4 => {
                p.cycles += 1;
                p.on_break(0x800E54E4);
                return;
            }
            0x800E54E8 => {
                p.cycles += 1;
                p.r[18] = p.lo;
                p.pc = 0x800E54EC;
            }
            0x800E54EC => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5500;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8013F260;
                return;
            }
            0x800E5500 => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E5514 } else { 0x800E5510 };
            }
            0x800E5510 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800E5514;
            }
            0x800E5514 => {
                p.cycles += 7;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w16(p.r[16].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E5530;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8013F260;
                return;
            }
            0x800E5530 => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E5544 } else { 0x800E5540 };
            }
            0x800E5540 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800E5544;
            }
            0x800E5544 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w16(p.r[16].wrapping_add(0x00000032), p.r[2] as u16);
                p.pc = 0x800E55FC;
            }
            0x800E5554 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E55E4 } else { 0x800E5578 };
            }
            0x800E5578 => {
                p.cycles += 23;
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
                p.pc = 0x800E55FC;
            }
            0x800E55D4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E55FC } else { 0x800E55E4 };
            }
            0x800E55E4 => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800E55FC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E4D8C;
                return;
            }
            0x800E55FC => {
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
            0x800E5628 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF18);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x000000F8)) as u32;
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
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
                p.pc = if b_taken { 0x800E56C4 } else { 0x800E567C };
                if b_taken { return; }
            }
            0x800E567C => {
                p.cycles += 2;
                p.r[31] = 0x800E5684;
                p.pc = 0x8015531C;
                return;
            }
            0x800E5684 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x10;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E56A0 } else { 0x800E569C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e569c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E569C => {
                p.cycles += 1;
                p.on_break(0x800E569C);
                return;
            }
            0x800E56A0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E56B8 } else { 0x800E56AC };
            }
            0x800E56AC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E56B8 } else { 0x800E56B4 };
            }
            0x800E56B4 => {
                p.cycles += 1;
                p.on_break(0x800E56B4);
                return;
            }
            0x800E56B8 => {
                p.cycles += 3;
                p.r[9] = p.lo;
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[9]);
                p.pc = 0x800E570C;
            }
            0x800E56C4 => {
                p.cycles += 2;
                p.r[31] = 0x800E56CC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E56CC => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x6;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E56E8 } else { 0x800E56E4 };
            }
            0x800E56E4 => {
                p.cycles += 1;
                p.on_break(0x800E56E4);
                return;
            }
            0x800E56E8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E5700 } else { 0x800E56F4 };
            }
            0x800E56F4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E5700 } else { 0x800E56FC };
            }
            0x800E56FC => {
                p.cycles += 1;
                p.on_break(0x800E56FC);
                return;
            }
            0x800E5700 => {
                p.cycles += 3;
                p.r[8] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[8]);
                p.pc = 0x800E570C;
            }
            0x800E570C => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[9] != 0u32;
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x800E572C } else { 0x800E571C };
            }
            0x800E571C => {
                p.cycles += 4;
                p.w8(p.r[29].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000029), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x0000002A), p.r[2] as u8);
                p.pc = 0x800E5738;
            }
            0x800E572C => {
                p.cycles += 3;
                p.w8(p.r[29].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000029), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000002A), 0u32 as u8);
                p.pc = 0x800E5738;
            }
            0x800E5738 => {
                p.cycles += 6;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.w8(p.r[29].wrapping_add(0x00000060), 0u32 as u8);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x800E5750;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CFD0;
                return;
            }
            0x800E5750 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.pc = if b_taken { 0x800E577C } else { 0x800E5760 };
            }
            0x800E5760 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[3] = 0u32 | 0x64;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E5780 } else { 0x800E5778 };
                if b_taken { return; }
            }
            0x800E5778 => {
                p.cycles += 1;
                p.r[17] = p.r[17] << 1;
                p.pc = 0x800E577C;
            }
            0x800E577C => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E5780;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5780(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5780 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000061);
                p.r[31] = 0x800E578C;
                p.r[6] = p.r[29].wrapping_add(0x00000064);
                p.pc = 0x8011D2C8;
                return;
            }
            0x800E578C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5798 };
                if b_taken { return; }
            }
            0x800E5798 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5814 } else { 0x800E57A8 };
            }
            0x800E57A8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E57B4;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800E57B4 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[9] = 0u32 | 0x1;
                p.w8(p.r[29].wrapping_add(0x00000080), p.r[9] as u8);
                p.r[31] = 0x800E57C8;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800E57C8 => {
                p.cycles += 13;
                p.r[19] = p.r[2].wrapping_add(0u32);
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
                p.pc = 0x8011CB50;
                return;
            }
            0x800E57FC => {
                p.cycles += 6;
                p.r[30] = p.r32(p.r[19].wrapping_add(0x00000090));
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[22] = p.r[19].wrapping_add(0x0000009C);
                p.r[21] = p.r[19].wrapping_add(0x000007C8);
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E5878;
            }
            0x800E5814 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E5820;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800E5820 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[31] = 0x800E582C;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800E582C => {
                p.cycles += 12;
                p.r[20] = p.r[2].wrapping_add(0u32);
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
                p.pc = 0x8011CB70;
                return;
            }
            0x800E585C => {
                p.cycles += 7;
                p.r[9] = p.r8(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[22] = p.r[20].wrapping_add(0x0000006C);
                p.r[21] = p.r[20].wrapping_add(0x00000808);
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.w8(p.r[29].wrapping_add(0x00000080), p.r[9] as u8);
                p.r[30] = p.r32(p.r[20].wrapping_add(0x00000030));
                p.r[8] = p.r32(p.r[20].wrapping_add(0x00000098));
                p.pc = 0x800E5878;
            }
            0x800E5878 => {
                p.cycles += 6;
                                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[8]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[9] != p.r[2];
                p.r[2] = if (p.r[17] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5910 } else { 0x800E5890 };
            }
            0x800E5890 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x51EB0000;
                p.pc = if b_taken { 0x800E5910 } else { 0x800E5898 };
            }
            0x800E5898 => {
                p.cycles += 25;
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
                p.pc = if b_taken { 0x800E5910 } else { 0x800E58FC };
            }
            0x800E58FC => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x800E5910;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E5F24;
                return;
            }
            0x800E5910 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5978 } else { 0x800E5920 };
                if b_taken { return; }
            }
            0x800E5920 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5930 };
                if b_taken { return; }
            }
            0x800E5930 => {
                p.cycles += 5;
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5948 } else { 0x800E5944 };
            }
            0x800E5944 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800E5948;
            }
            0x800E5948 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[19].wrapping_add(0x000006FC);
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5958 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5958(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5958 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E5964;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x800E5964 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E5970;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800E5970 => {
                p.cycles += 2;
                p.pc = 0x800E5EF0;
                return;
            }
            0x800E5978 => {
                p.cycles += 4;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000080)) as u32;
                                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5988 };
                if b_taken { return; }
            }
            0x800E5988 => {
                p.cycles += 2;
                p.r[31] = 0x800E5990;
                p.pc = 0x8011E214;
                return;
            }
            0x800E5990 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E59A4 } else { 0x800E599C };
            }
            0x800E599C => {
                p.cycles += 2;
                let b_taken = p.r[30] != p.r[2];
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E59A4 };
                if b_taken { return; }
            }
            0x800E59A4 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x800E59B4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.pc = 0x80114C5C;
                return;
            }
            0x800E59B4 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E59BC };
                if b_taken { return; }
            }
            0x800E59BC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5A00 } else { 0x800E59C4 };
            }
            0x800E59C4 => {
                p.cycles += 2;
                p.r[31] = 0x800E59CC;
                p.pc = 0x80138888;
                return;
            }
            0x800E59CC => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[3] = p.r[17].wrapping_add(0xFFFFFFF9);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5A00 } else { 0x800E59E0 };
            }
            0x800E59E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000015)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800E5A00 } else { 0x800E59F0 };
            }
            0x800E59F0 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[31] = 0x800E5A00;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E5A00 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[3] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5A34 } else { 0x800E5A08 };
                if b_taken { return; }
            }
            0x800E5A08 => {
                p.cycles += 2;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5A18 } else { 0x800E5A10 };
            }
            0x800E5A10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5A28 } else { 0x800E5A18 };
            }
            0x800E5A18 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E5A2C } else { 0x800E5A20 };
                if b_taken { return; }
            }
            0x800E5A20 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x800E5A2C;
                return;
            }
            0x800E5A28 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x8;
                p.pc = 0x800E5A2C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5a2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5A2C => {
                p.cycles += 2;
                p.r[31] = 0x800E5A34;
                p.r[5] = p.r[23].wrapping_add(0x000000A8);
                p.pc = 0x80112C90;
                return;
            }
            0x800E5A34 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] >> 31;
                p.pc = if b_taken { 0x800E5A4C } else { 0x800E5A44 };
            }
            0x800E5A44 => {
                p.cycles += 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800E5A4C;
            }
            0x800E5A4C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5A7C } else { 0x800E5A5C };
            }
            0x800E5A5C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5A7C } else { 0x800E5A6C };
            }
            0x800E5A6C => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E5A78 } else { 0x800E5A74 };
            }
            0x800E5A74 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0x00000003);
                p.pc = 0x800E5A78;
            }
            0x800E5A78 => {
                p.cycles += 1;
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800E5A7C;
            }
            0x800E5A7C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E5ABC } else { 0x800E5A8C };
            }
            0x800E5A8C => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000098));
                                let b_taken = p.r[9] == 0u32;
                p.pc = if b_taken { 0x800E5ABC } else { 0x800E5A9C };
            }
            0x800E5A9C => {
                p.cycles += 5;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[8] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800E5ABC } else { 0x800E5AB0 };
            }
            0x800E5AB0 => {
                p.cycles += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.w8(p.r[9].wrapping_add(0x00000000), p.r[8] as u8);
                p.pc = 0x800E5ABC;
            }
            0x800E5ABC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5ACC };
                if b_taken { return; }
            }
            0x800E5ACC => {
                p.cycles += 2;
                p.r[31] = 0x800E5AD4;
                p.pc = 0x8011EDC4;
                return;
            }
            0x800E5AD4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5B3C } else { 0x800E5AE0 };
            }
            0x800E5AE0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5B08 } else { 0x800E5AF0 };
            }
            0x800E5AF0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                p.pc = 0x800E5B3C;
            }
            0x800E5B08 => {
                p.cycles += 5;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[9] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800E5B3C } else { 0x800E5B1C };
            }
            0x800E5B1C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000008C)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w16(p.r[18].wrapping_add(0x0000008C), p.r[2] as u16);
                p.pc = 0x800E5B3C;
            }
            0x800E5B3C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E5B84 } else { 0x800E5B4C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5b4c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5B4C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5B84 } else { 0x800E5B5C };
            }
            0x800E5B5C => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[8] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5B84 } else { 0x800E5B6C };
            }
            0x800E5B6C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5B84 } else { 0x800E5B74 };
            }
            0x800E5B74 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w32(p.r[18].wrapping_add(0x000000A4), p.r[2]);
                p.pc = 0x800E5B84;
            }
            0x800E5B84 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E5C20 } else { 0x800E5B94 };
            }
            0x800E5B94 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5C20 } else { 0x800E5BA4 };
            }
            0x800E5BA4 => {
                p.cycles += 2;
                p.r[31] = 0x800E5BAC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80114E88;
                return;
            }
            0x800E5BAC => {
                p.cycles += 2;
                p.r[31] = 0x800E5BB4;
                p.pc = 0x8011E16C;
                return;
            }
            0x800E5BB4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800E5BC0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800E5BC0 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000090));
                                let b_taken = p.r[9] == 0u32;
                p.pc = if b_taken { 0x800E5BF0 } else { 0x800E5BD0 };
            }
            0x800E5BD0 => {
                p.cycles += 5;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.r[2] = p.r[8] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800E5BF0 } else { 0x800E5BE4 };
            }
            0x800E5BE4 => {
                p.cycles += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                p.w8(p.r[9].wrapping_add(0x00000000), p.r[8] as u8);
                p.pc = 0x800E5BF0;
            }
            0x800E5BF0 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                let b_taken = p.r[9] == 0u32;
                p.pc = if b_taken { 0x800E5C20 } else { 0x800E5C00 };
            }
            0x800E5C00 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5C1C } else { 0x800E5C10 };
            }
            0x800E5C10 => {
                p.cycles += 3;
                p.w32(p.r[19].wrapping_add(0x000000CC), 0u32);
                p.pc = 0x800E5C20;
            }
            0x800E5C1C => {
                p.cycles += 1;
                p.w32(p.r[20].wrapping_add(0x00000098), 0u32);
                p.pc = 0x800E5C20;
            }
            0x800E5C20 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5C30 };
                if b_taken { return; }
            }
            0x800E5C30 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5C50 };
                if b_taken { return; }
            }
            0x800E5C50 => {
                p.cycles += 2;
                p.r[31] = 0x800E5C58;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E5C58 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E5C74 } else { 0x800E5C64 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5c64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5C64 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5C74 };
                if b_taken { return; }
            }
            0x800E5C74 => {
                p.cycles += 2;
                let b_taken = p.r[30] != p.r[2];
                p.pc = if b_taken { 0x800E5C88 } else { 0x800E5C7C };
            }
            0x800E5C7C => {
                p.cycles += 3;
                p.r[17] = 0u32 | 0x6;
                p.r[9] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[9]);
                p.pc = 0x800E5C88;
            }
            0x800E5C88 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                let b_taken = p.r[8] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E5E30 } else { 0x800E5C98 };
                if b_taken { return; }
            }
            0x800E5C98 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5E30 } else { 0x800E5CA0 };
                if b_taken { return; }
            }
            0x800E5CA0 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000068));
                                let b_taken = p.r[9] == 0u32;
                p.r[2] = 0u32 | 0x1000;
                p.pc = if b_taken { 0x800E5CD4 } else { 0x800E5CB0 };
            }
            0x800E5CB0 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000004));
                                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000008));
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.pc = 0x800E5CE0;
            }
            0x800E5CD4 => {
                p.cycles += 3;
                p.w16(p.r[29].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.pc = 0x800E5CE0;
            }
            0x800E5CE0 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0x000000A8);
                p.r[31] = 0x800E5CEC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011C8E4;
                return;
            }
            0x800E5CEC => {
                p.cycles += 2;
                p.r[31] = 0x800E5CF4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800E5CF4 => {
                p.cycles += 5;
                p.r[16] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x800E5D08;
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x80138878;
                return;
            }
            0x800E5D08 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[30] != p.r[2];
                p.r[2] = 0u32 | 0x1000;
                p.pc = if b_taken { 0x800E5DE4 } else { 0x800E5D14 };
                if b_taken { return; }
            }
            0x800E5D14 => {
                p.cycles += 10;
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
                p.pc = 0x8011C3EC;
                return;
            }
            0x800E5D3C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5D64 } else { 0x800E5D48 };
            }
            0x800E5D48 => {
                p.cycles += 2;
                p.r[31] = 0x800E5D50;
                p.pc = 0x801108F8;
                return;
            }
            0x800E5D50 => {
                p.cycles += 2;
                p.r[31] = 0x800E5D58;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011090C;
                return;
            }
            0x800E5D58 => {
                p.cycles += 3;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[16] = 0u32 | 0xA;
                p.pc = 0x800E5D6C;
            }
            0x800E5D64 => {
                p.cycles += 2;
                p.r[19] = p.r32(p.r[23].wrapping_add(0x0000011C));
                p.r[16] = 0u32 | 0x1E;
                p.pc = 0x800E5D6C;
            }
            0x800E5D6C => {
                p.cycles += 2;
                p.r[31] = 0x800E5D74;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800E5D74 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E5DB0 } else { 0x800E5D80 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5d80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5D80 => {
                p.cycles += 12;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[7] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[29].wrapping_add(0x00000040);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x64;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800E5DB0;
                p.r[5] = p.r[8].wrapping_add(0x00000020);
                p.pc = 0x8014B820;
                return;
            }
            0x800E5DB0 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x3;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[16] = p.r[23].wrapping_add(0x000000A8);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w8(p.r[9].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[31] = 0x800E5DD0;
                p.pc = 0x80111888;
                return;
            }
            0x800E5DD0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E5DDC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800E5DDC => {
                p.cycles += 2;
                p.pc = 0x800E5E1C;
            }
            0x800E5DE4 => {
                p.cycles += 2;
                p.r[31] = 0x800E5DEC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801152E0;
                return;
            }
            0x800E5DEC => {
                p.cycles += 9;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.r[31] = 0x800E5E10;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8014B504;
                return;
            }
            0x800E5E10 => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[8].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x800E5E1C;
            }
            0x800E5E1C => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5E24 };
            }
            0x800E5E24 => {
                p.cycles += 3;
                p.w32(p.r[23].wrapping_add(0x00000008), 0u32);
                p.pc = 0x800E5EA0;
            }
            0x800E5E30 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5E40 };
            }
            0x800E5E40 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000061)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[31] = 0x800E5E50;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E5E50 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E5EA0 } else { 0x800E5E68 };
            }
            0x800E5E68 => {
                p.cycles += 6;
                p.r[6] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[6] << 24;
                p.r[31] = 0x800E5E80;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.pc = 0x80124718;
                return;
            }
            0x800E5E80 => {
                p.cycles += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3;
                p.r[4] = p.r[9].wrapping_add(0x00000020);
                p.w8(p.r[8].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[31] = 0x800E5EA0;
                p.pc = 0x8011216C;
                return;
            }
            0x800E5EA0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5EB0 };
            }
            0x800E5EB0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5EC0 };
            }
            0x800E5EC0 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E5EF0 } else { 0x800E5EEC };
            }
            0x800E5EEC => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x0000001A), 0u32 as u16);
                p.pc = 0x800E5EF0;
            }
            0x800E5EF0 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800E5F24 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800E5F4C } else { 0x800E5F40 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e5f40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E5F40 => {
                p.cycles += 3;
                p.r[16] = p.r[4].wrapping_add(0x00000234);
                p.r[4] = p.r[4].wrapping_add(0x0000014C);
                p.pc = 0x800E5F54;
            }
            0x800E5F4C => {
                p.cycles += 2;
                p.r[16] = p.r[4].wrapping_add(0x000000D8);
                p.r[4] = p.r[4].wrapping_add(0x000004FC);
                p.pc = 0x800E5F54;
            }
            0x800E5F54 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000364);
                p.pc = if b_taken { 0x800E5F7C } else { 0x800E5F70 };
            }
            0x800E5F70 => {
                p.cycles += 3;
                p.r[2] = p.r[17] >> 31;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800E5F7C;
            }
            0x800E5F7C => {
                p.cycles += 3;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.r[31] = 0x800E5F88;
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x80138878;
                return;
            }
            0x800E5F88 => {
                p.cycles += 7;
                p.r[2] = if (p.r[17] as i32) < 40 { 1 } else { 0 };
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[17] as u16);
                p.w8(p.r[16].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x78;
                p.pc = if b_taken { 0x800E5FE0 } else { 0x800E5FA4 };
            }
            0x800E5FA4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 801 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x51EB0000;
                p.pc = if b_taken { 0x800E5FB8 } else { 0x800E5FB0 };
            }
            0x800E5FB0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x12C;
                p.pc = 0x800E5FE0;
            }
            0x800E5FB8 => {
                p.cycles += 10;
                p.r[3] = p.r[3] | 0x851F;
                p.r[2] = 0u32 | 0x320;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 8) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0u32 | 0x12C;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800E5FE0;
            }
            0x800E5FE0 => {
                p.cycles += 7;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E5FFC => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[7].wrapping_add(0u32);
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
                p.pc = if b_taken { 0x800E6058 } else { 0x800E603C };
            }
            0x800E603C => {
                p.cycles += 7;
                p.r[18] = p.r[4].wrapping_add(0x000005A4);
                p.r[30] = p.r[4].wrapping_add(0x0000009C);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001C6)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000006DC);
                p.r[22] = p.r[4].wrapping_add(0x0000014C);
                p.r[21] = p.r[4].wrapping_add(0x000007C4);
                p.pc = 0x800E6070;
            }
            0x800E6058 => {
                p.cycles += 6;
                p.r[18] = p.r[4].wrapping_add(0x000005E4);
                p.r[30] = p.r[4].wrapping_add(0x0000006C);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000576)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x0000071C);
                p.r[22] = p.r[4].wrapping_add(0x000004FC);
                p.r[21] = p.r[4].wrapping_add(0x00000804);
                p.pc = 0x800E6070;
            }
            0x800E6070 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E60E0 } else { 0x800E6088 };
            }
            0x800E6088 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800E60E0 } else { 0x800E6098 };
            }
            0x800E6098 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[8] != p.r[2];
                p.pc = if b_taken { 0x800E60E0 } else { 0x800E60A8 };
            }
            0x800E60A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000027)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E60E0 } else { 0x800E60B8 };
            }
            0x800E60B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000028)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E60E0 } else { 0x800E60C8 };
            }
            0x800E60C8 => {
                p.cycles += 6;
                p.w8(p.r[30].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[30].wrapping_add(0x0000000B), 0u32 as u8);
                p.w16(p.r[18].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000072), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000102), 0u32 as u16);
                p.pc = 0x800E60E0;
            }
            0x800E60E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800E6B44 } else { 0x800E60F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e60f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E60F0 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[8] != p.r[2];
                p.pc = if b_taken { 0x800E6180 } else { 0x800E6100 };
            }
            0x800E6100 => {
                p.cycles += 2;
                p.r[31] = 0x800E6108;
                p.pc = 0x8015531C;
                return;
            }
            0x800E6108 => {
                p.cycles += 2;
                p.r[31] = 0x800E6110;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6110 => {
                p.cycles += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x1C0;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E612C } else { 0x800E6128 };
            }
            0x800E6128 => {
                p.cycles += 1;
                p.on_break(0x800E6128);
                return;
            }
            0x800E612C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E6144 } else { 0x800E6138 };
            }
            0x800E6138 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E6144 } else { 0x800E6140 };
            }
            0x800E6140 => {
                p.cycles += 1;
                p.on_break(0x800E6140);
                return;
            }
            0x800E6144 => {
                p.cycles += 15;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = 0x55550000;
                p.r[8] = p.lo;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[8] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[30].wrapping_add(0x00000027), p.r[3] as u8);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[17] = p.r[8].wrapping_sub(p.r[2]);
                p.pc = 0x800E62B8;
                return;
            }
            0x800E6180 => {
                p.cycles += 3;
                p.w8(p.r[30].wrapping_add(0x00000027), 0u32 as u8);
                p.r[31] = 0x800E618C;
                p.r[20] = 0u32 | 0x60;
                p.pc = 0x8015531C;
                return;
            }
            0x800E618C => {
                p.cycles += 2;
                p.r[31] = 0x800E6194;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6194 => {
                p.cycles += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x120;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E61B0 } else { 0x800E61AC };
            }
            0x800E61AC => {
                p.cycles += 1;
                p.on_break(0x800E61AC);
                return;
            }
            0x800E61B0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E61C8 } else { 0x800E61BC };
            }
            0x800E61BC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E61C8 } else { 0x800E61C4 };
            }
            0x800E61C4 => {
                p.cycles += 1;
                p.on_break(0x800E61C4);
                return;
            }
            0x800E61C8 => {
                p.cycles += 17;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0u32 | 0x64;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[31] = 0x800E620C;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800E620C => {
                p.cycles += 2;
                p.r[31] = 0x800E6214;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6214 => {
                p.cycles += 5;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.op_div(p.r[20], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E622C } else { 0x800E6228 };
                if b_taken { return; }
            }
            0x800E6228 => {
                p.cycles += 1;
                p.on_break(0x800E6228);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

