// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E90BC {
        if v_pc < 0x800E8650 {
            if v_pc >= 0x800E803C && v_pc <= 0x800E81D8 { f_800e803c(p); return; }
            if v_pc >= 0x800E81DC && v_pc <= 0x800E837C { f_800e81dc(p); return; }
            if v_pc >= 0x800E8384 && v_pc <= 0x800E84E4 { f_800e8384(p); return; }
            if v_pc >= 0x800E84FC && v_pc <= 0x800E8648 { f_800e84fc(p); return; }
        } else {
            if v_pc >= 0x800E8650 && v_pc <= 0x800E880C { f_800e8650(p); return; }
            if v_pc >= 0x800E882C && v_pc <= 0x800E8A70 { f_800e882c(p); return; }
            if v_pc >= 0x800E8A84 && v_pc <= 0x800E8D64 { f_800e8a84(p); return; }
            if v_pc >= 0x800E8D7C && v_pc <= 0x800E8F24 { f_800e8d7c(p); return; }
            if v_pc >= 0x800E8F38 && v_pc <= 0x800E90AC { f_800e8f38(p); return; }
        }
    } else {
        if v_pc < 0x800E9938 {
            if v_pc >= 0x800E90BC && v_pc <= 0x800E92D8 { f_800e90bc(p); return; }
            if v_pc >= 0x800E92E8 && v_pc <= 0x800E9428 { f_800e92e8(p); return; }
            if v_pc >= 0x800E9430 && v_pc <= 0x800E9564 { f_800e9430(p); return; }
            if v_pc >= 0x800E9578 && v_pc <= 0x800E9764 { f_800e9578(p); return; }
            if v_pc >= 0x800E977C && v_pc <= 0x800E9934 { f_800e977c(p); return; }
        } else {
            if v_pc >= 0x800E9938 && v_pc <= 0x800E9A80 { f_800e9938(p); return; }
            if v_pc >= 0x800E9A84 && v_pc <= 0x800E9B94 { f_800e9a84(p); return; }
            if v_pc >= 0x800E9B98 && v_pc <= 0x800E9DD0 { f_800e9b98(p); return; }
            if v_pc >= 0x800E9DF0 && v_pc <= 0x800E9F7C { f_800e9df0(p); return; }
            if v_pc >= 0x800E9F84 && v_pc <= 0x800E9FEC { f_800e9f84(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800e803c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E803C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E803C); return;
            }
            0x800E8040 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E8058 } else { 0x800E804C };
            }
            0x800E804C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E8058 } else { 0x800E8054 };
            }
            0x800E8054 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E8054); return;
            }
            0x800E8058 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000730), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000510), p.r[4] as u16);
                p.r[31] = 0x800E8070;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8070 => {
                cyc += 32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[5] = 0x51EB0000;
                p.r[5] = 0x51EB851F;
                p.op_mult(p.r[4], p.r[5]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000572)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000005C0), p.r[3]);
                cur_pc = 0x800E80F0;
            }
            0x800E80F0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8158 } else { 0x800E8100 };
            }
            0x800E8100 => {
                cyc += 2;
                p.r[31] = 0x800E8108;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8108 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000516)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000516)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800E8158 } else { 0x800E812C };
            }
            0x800E812C => {
                cyc += 7;
                p.w8(p.r[16].wrapping_add(0x00000079), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000518)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E8158 } else { 0x800E8148 };
            }
            0x800E8148 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E8154;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80124C00; return;
            }
            0x800E8154 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000518), 0u32 as u16);
                cur_pc = 0x800E8158;
            }
            0x800E8158 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x000000E6), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000075), 0u32 as u8);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E81C8 } else { 0x800E8170 };
            }
            0x800E8170 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E81C8 } else { 0x800E8180 };
            }
            0x800E8180 => {
                cyc += 2;
                p.r[31] = 0x800E8188;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E8604; return;
            }
            0x800E8188 => {
                cyc += 2;
                p.r[31] = 0x800E8190;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E88C8; return;
            }
            0x800E8190 => {
                cyc += 2;
                p.r[31] = 0x800E8198;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EC3A4; return;
            }
            0x800E8198 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E81B0 } else { 0x800E81A8 };
            }
            0x800E81A8 => {
                cyc += 2;
                p.r[31] = 0x800E81B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9950; return;
            }
            0x800E81B0 => {
                cyc += 2;
                p.r[31] = 0x800E81B8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E8A84; return;
            }
            0x800E81B8 => {
                cyc += 2;
                p.r[31] = 0x800E81C0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3BB8; return;
            }
            0x800E81C0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E81DC; return;
            }
            0x800E81C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E81DC; return; }
                cur_pc = 0x800E81D8;
            }
            0x800E81D8 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.cycles = cyc; p.pc = 0x800E81DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e81dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E81DC => {
                cyc += 2;
                p.r[31] = 0x800E81E4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E8F38; return;
            }
            0x800E81E4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E83D0; return; }
                cur_pc = 0x800E81F4;
            }
            0x800E81F4 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E8208;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E8208 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = if b_taken { 0x800E821C } else { 0x800E8218 };
            }
            0x800E8218 => {
                cyc += 1;
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                cur_pc = 0x800E821C;
            }
            0x800E821C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E83BC; return; }
                cur_pc = 0x800E822C;
            }
            0x800E822C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                if b_taken { p.cycles = cyc; p.pc = 0x800E83BC; return; }
                cur_pc = 0x800E8248;
            }
            0x800E8248 => {
                cyc += 2;
                p.r[31] = 0x800E8250;
                p.r[5] = 0x00000019;
                p.cycles = cyc; p.pc = 0x800FE478; return;
            }
            0x800E8250 => {
                cyc += 7;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000071), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E83D0; return; }
                cur_pc = 0x800E826C;
            }
            0x800E826C => {
                cyc += 2;
                p.r[31] = 0x800E8274;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8274 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800E8290 } else { 0x800E828C };
            }
            0x800E828C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x800E8290;
            }
            0x800E8290 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E82D0 } else { 0x800E82CC };
            }
            0x800E82CC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E82CC); return;
            }
            0x800E82D0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E82E8 } else { 0x800E82DC };
            }
            0x800E82DC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E82E8 } else { 0x800E82E4 };
            }
            0x800E82E4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E82E4); return;
            }
            0x800E82E8 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E83D0; return; }
                cur_pc = 0x800E82FC;
            }
            0x800E82FC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000624)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8384; return; }
                cur_pc = 0x800E8318;
            }
            0x800E8318 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000066C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8384; return; }
                cur_pc = 0x800E8334;
            }
            0x800E8334 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006B4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8384; return; }
                cur_pc = 0x800E8350;
            }
            0x800E8350 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800E8384; return; }
                cur_pc = 0x800E836C;
            }
            0x800E836C => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000000B;
                p.r[31] = 0x800E837C;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E837C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E83D0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8384(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E8384 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -9759 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E83D0 } else { 0x800E8398 };
            }
            0x800E8398 => {
                cyc += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E83B0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800E83B0 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                cur_pc = 0x800E83D0;
            }
            0x800E83BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000071)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E83D0 } else { 0x800E83CC };
            }
            0x800E83CC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000071), 0u32 as u8);
                cur_pc = 0x800E83D0;
            }
            0x800E83D0 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E83E4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80114B70; return;
            }
            0x800E83E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E84B8 } else { 0x800E83F4 };
            }
            0x800E83F4 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.r[2] = p.r8(p.r[3]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8470 } else { 0x800E840C };
            }
            0x800E840C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8438 } else { 0x800E841C };
            }
            0x800E841C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8438 } else { 0x800E842C };
            }
            0x800E842C => {
                cyc += 3;
                p.w8(p.r[3], 0u32 as u8);
                cur_pc = 0x800E84B8;
            }
            0x800E8438 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E8460 } else { 0x800E8450 };
            }
            0x800E8450 => {
                cyc += 2;
                p.r[31] = 0x800E8458;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F4058; return;
            }
            0x800E8458 => {
                cyc += 2;
                cur_pc = 0x800E84B8;
            }
            0x800E8460 => {
                cyc += 2;
                p.r[31] = 0x800E8468;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F4CC0; return;
            }
            0x800E8468 => {
                cyc += 2;
                cur_pc = 0x800E84B8;
            }
            0x800E8470 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E84B8 } else { 0x800E8480 };
            }
            0x800E8480 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E84A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x800E84A0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000850));
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x800E84B8;
            }
            0x800E84B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E84E4 } else { 0x800E84C8 };
            }
            0x800E84C8 => {
                cyc += 2;
                p.r[31] = 0x800E84D0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DF3EC; return;
            }
            0x800E84D0 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E84DC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DF594; return;
            }
            0x800E84DC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E84FC; return;
            }
            0x800E84E4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000053E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000744), p.r[3]);
                p.cycles = cyc; p.pc = 0x800E84FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e84fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E84FC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E8514 } else { 0x800E8510 };
            }
            0x800E8510 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E8514;
            }
            0x800E8514 => {
                cyc += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000047E), p.r[3] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E8554 } else { 0x800E852C };
            }
            0x800E852C => {
                cyc += 2;
                p.r[31] = 0x800E8534;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011EC0C; return;
            }
            0x800E8534 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E85A0 } else { 0x800E8548 };
            }
            0x800E8548 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000008B), p.r[2] as u8);
                p.r[4] = p.r[16];
                cur_pc = 0x800E85A4;
            }
            0x800E8554 => {
                cyc += 2;
                p.r[31] = 0x800E855C;
                p.cycles = cyc; p.pc = 0x8011ECC4; return;
            }
            0x800E855C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800E857C } else { 0x800E8570 };
            }
            0x800E8570 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                p.r[4] = p.r[16];
                cur_pc = 0x800E85A4;
            }
            0x800E857C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E8588;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011EC0C; return;
            }
            0x800E8588 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E85A4 } else { 0x800E859C };
            }
            0x800E859C => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000008B), 0u32 as u8);
                cur_pc = 0x800E85A0;
            }
            0x800E85A0 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800E85A4;
            }
            0x800E85A4 => {
                cyc += 2;
                p.r[31] = 0x800E85AC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80114F24; return;
            }
            0x800E85AC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000598));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E85D4 } else { 0x800E85BC };
            }
            0x800E85BC => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[4] = p.r[16];
                p.r[31] = 0x800E85CC;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FFEFC; return;
            }
            0x800E85CC => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x00000598), 0u32);
                p.r[4] = p.r[16];
                cur_pc = 0x800E85D4;
            }
            0x800E85D4 => {
                cyc += 2;
                p.r[31] = 0x800E85DC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DFA20; return;
            }
            0x800E85DC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E85E8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DE4E8; return;
            }
            0x800E85E8 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E8604 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E862C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E862C => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800E8648 } else { 0x800E863C };
            }
            0x800E863C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x800E8650; return;
            }
            0x800E8648 => {
                cyc += 2;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.cycles = cyc; p.pc = 0x800E8650; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8650(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E8650 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E8688;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E8688 => {
                cyc += 11;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8730 } else { 0x800E86B4 };
            }
            0x800E86B4 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E86EC } else { 0x800E86CC };
            }
            0x800E86CC => {
                cyc += 2;
                p.r[31] = 0x800E86D4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E86D4 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000046C), p.r[3] as u16);
                cur_pc = 0x800E872C;
            }
            0x800E86EC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8728 } else { 0x800E8704 };
            }
            0x800E8704 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                p.r[31] = 0x800E8710;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8710 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000046E), p.r[3] as u16);
                cur_pc = 0x800E8730;
            }
            0x800E8728 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                cur_pc = 0x800E872C;
            }
            0x800E872C => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000046E), 0u32 as u16);
                cur_pc = 0x800E8730;
            }
            0x800E8730 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E874C } else { 0x800E8740 };
            }
            0x800E8740 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                cur_pc = 0x800E874C;
            }
            0x800E874C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4320 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x800E8784 } else { 0x800E8760 };
            }
            0x800E8760 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8894; return; }
                cur_pc = 0x800E8770;
            }
            0x800E8770 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8894; return; }
                cur_pc = 0x800E8784;
            }
            0x800E8784 => {
                cyc += 8;
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[3] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E87B0 } else { 0x800E87A4 };
            }
            0x800E87A4 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000035), p.r[3] as u8);
                cur_pc = 0x800E87B4;
            }
            0x800E87B0 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000035), 0u32 as u8);
                cur_pc = 0x800E87B4;
            }
            0x800E87B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E87DC } else { 0x800E87D0 };
            }
            0x800E87D0 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000036), p.r[2] as u8);
                cur_pc = 0x800E87E0;
            }
            0x800E87DC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000036), 0u32 as u8);
                cur_pc = 0x800E87E0;
            }
            0x800E87E0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E880C } else { 0x800E87FC };
            }
            0x800E87FC => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000037), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000038), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E8858; return;
            }
            0x800E880C => {
                cyc += 8;
                p.w8(p.r[16].wrapping_add(0x00000037), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x800E8838 } else { 0x800E882C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e882c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E882C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000038), p.r[2] as u8);
                cur_pc = 0x800E8858;
            }
            0x800E8838 => {
                cyc += 8;
                p.w8(p.r[16].wrapping_add(0x00000038), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E8868 } else { 0x800E8858 };
            }
            0x800E8858 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000039), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000003A), p.r[2] as u8);
                cur_pc = 0x800E88B0;
            }
            0x800E8868 => {
                cyc += 8;
                p.w8(p.r[16].wrapping_add(0x00000039), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E88AC } else { 0x800E8888 };
            }
            0x800E8888 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000003A), p.r[2] as u8);
                cur_pc = 0x800E88B0;
            }
            0x800E8894 => {
                cyc += 6;
                p.w8(p.r[16].wrapping_add(0x00000034), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000035), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000036), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000037), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000038), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000039), 0u32 as u8);
                cur_pc = 0x800E88AC;
            }
            0x800E88AC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000003A), 0u32 as u8);
                cur_pc = 0x800E88B0;
            }
            0x800E88B0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E88C8 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                p.r[4] = p.r[16].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[31] = 0x800E88F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E88F8 => {
                cyc += 26;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E4));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x800E8960;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E8960 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x000004C4), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8990 } else { 0x800E8974 };
            }
            0x800E8974 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E89A0 } else { 0x800E8990 };
            }
            0x800E8990 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x0000045B), 0u32 as u8);
                cur_pc = 0x800E89A0;
            }
            0x800E89A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E89B4 } else { 0x800E89B0 };
            }
            0x800E89B0 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                cur_pc = 0x800E89B4;
            }
            0x800E89B4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800E89C4;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E89C4 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000494);
                p.w16(p.r[16].wrapping_add(0x00000494), p.r[2] as u16);
                p.r[31] = 0x800E89D4;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E89D4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E89E8 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004EC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004F0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E8A38;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E8A38 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x000004CC), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E8A50 } else { 0x800E8A4C };
            }
            0x800E8A4C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x800E8A50;
            }
            0x800E8A50 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800E8A60;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E8A60 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000048E);
                p.w16(p.r[16].wrapping_add(0x0000048E), p.r[2] as u16);
                p.r[31] = 0x800E8A70;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E8A70 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8a84(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E8A84 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8B08 } else { 0x800E8ABC };
            }
            0x800E8ABC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000588)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800E8B08 } else { 0x800E8AD0 };
            }
            0x800E8AD0 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800E8ADC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E8ADC => {
                cyc += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                cur_pc = 0x800E8B08;
            }
            0x800E8B08 => {
                cyc += 2;
                p.r[31] = 0x800E8B10;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8B10 => {
                cyc += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8D30 } else { 0x800E8B44 };
            }
            0x800E8B44 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000005A0));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000536)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E8B78 } else { 0x800E8B74 };
            }
            0x800E8B74 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E8B74); return;
            }
            0x800E8B78 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E8B90 } else { 0x800E8B84 };
            }
            0x800E8B84 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E8B90 } else { 0x800E8B8C };
            }
            0x800E8B8C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E8B8C); return;
            }
            0x800E8B90 => {
                cyc += 5;
                p.r[18] = p.lo;
                                p.r[2] = if (p.r[18] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8BA8 } else { 0x800E8BA4 };
            }
            0x800E8BA4 => {
                cyc += 1;
                p.r[18] = 0x00000064;
                cur_pc = 0x800E8BA8;
            }
            0x800E8BA8 => {
                cyc += 31;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000578)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000057A)) as u32;
                p.r[4] = 0x00000064;
                p.r[19] = p.r[4].wrapping_sub(p.r[18]);
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[19], p.r[3]);
                p.r[3] = p.lo;
                p.r[17] = 0x51EB0000;
                p.r[17] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[17]);
                p.r[6] = p.hi;
                                                p.op_mult(p.r[3], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[6] as i32) >> 5) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000580), p.r[4] as u16);
                p.r[31] = 0x800E8C24;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E8C24 => {
                cyc += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[3] = p.hi;
                p.r[4] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000580)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E8C78 } else { 0x800E8C68 };
            }
            0x800E8C68 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000582)) as u32;
                cur_pc = 0x800E8D18;
            }
            0x800E8C78 => {
                cyc += 33;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000057C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000057E)) as u32;
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[19], p.r[3]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                                                p.op_mult(p.r[3], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[8] as i32) >> 5) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 5) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000580)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800E8D0C } else { 0x800E8CFC };
            }
            0x800E8CFC => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                cur_pc = 0x800E8D18;
            }
            0x800E8D0C => {
                cyc += 3;
                p.r[2] = 0x00000003;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000586)) as u32;
                cur_pc = 0x800E8D18;
            }
            0x800E8D18 => {
                cyc += 6;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800E8DDC; return;
            }
            0x800E8D30 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8DDC; return; }
                cur_pc = 0x800E8D40;
            }
            0x800E8D40 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 1201 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8D9C; return; }
                cur_pc = 0x800E8D54;
            }
            0x800E8D54 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000800;
                if b_taken { p.cycles = cyc; p.pc = 0x800E8D9C; return; }
                cur_pc = 0x800E8D64;
            }
            0x800E8D64 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00020000;
                p.r[2] = 0x00021340;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E8D80 } else { 0x800E8D7C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8d7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E8D7C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E8D7C); return;
            }
            0x800E8D80 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E8D98 } else { 0x800E8D8C };
            }
            0x800E8D8C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E8D98 } else { 0x800E8D94 };
            }
            0x800E8D94 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E8D94); return;
            }
            0x800E8D98 => {
                cyc += 1;
                p.r[3] = p.lo;
                cur_pc = 0x800E8D9C;
            }
            0x800E8D9C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E8DB8 } else { 0x800E8DB4 };
            }
            0x800E8DB4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E8DB8;
            }
            0x800E8DB8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800E8DDC } else { 0x800E8DC4 };
            }
            0x800E8DC4 => {
                cyc += 6;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800E8DDC;
            }
            0x800E8DDC => {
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
            0x800E8DFC => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000083), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8EA8 } else { 0x800E8E20 };
            }
            0x800E8E20 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000524), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8E80 } else { 0x800E8E50 };
            }
            0x800E8E50 => {
                cyc += 2;
                p.r[31] = 0x800E8E58;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800E8E58 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E8EB0 } else { 0x800E8E68 };
            }
            0x800E8E68 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005A0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                cur_pc = 0x800E8EB0;
            }
            0x800E8E80 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E8EB0 } else { 0x800E8E9C };
            }
            0x800E8E9C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000083), p.r[2] as u8);
                cur_pc = 0x800E8EB0;
            }
            0x800E8EA8 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x00000524), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000045A), 0u32 as u8);
                cur_pc = 0x800E8EB0;
            }
            0x800E8EB0 => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x00000474), 0u32 as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8EE0 } else { 0x800E8EC4 };
            }
            0x800E8EC4 => {
                cyc += 7;
                p.w8(p.r[16].wrapping_add(0x0000003D), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000574)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.w16(p.r[16].wrapping_add(0x00000572), p.r[2] as u16);
                p.r[31] = 0x800E8EE0;
                p.cycles = cyc; p.pc = 0x800FF878; return;
            }
            0x800E8EE0 => {
                cyc += 9;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000046E), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8F20 } else { 0x800E8F04 };
            }
            0x800E8F04 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000524), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                cur_pc = 0x800E8F24;
            }
            0x800E8F20 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                cur_pc = 0x800E8F24;
            }
            0x800E8F24 => {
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

pub fn f_800e8f38(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E8F38 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800E8F50;
                p.r[4] = p.r[16].wrapping_add(0x00000044);
                p.cycles = cyc; p.pc = 0x800EC938; return;
            }
            0x800E8F50 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000458)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E8FE4 } else { 0x800E8F60 };
            }
            0x800E8F60 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E8F80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E8F80 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E8F94 } else { 0x800E8F90 };
            }
            0x800E8F90 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E8F94;
            }
            0x800E8F94 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E8FE4 } else { 0x800E8FA0 };
            }
            0x800E8FA0 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), p.r[2] as u8);
                p.r[31] = 0x800E8FAC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E8FAC => {
                cyc += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000472), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E8FE4 } else { 0x800E8FD8 };
            }
            0x800E8FD8 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000458), 0u32 as u8);
                p.r[31] = 0x800E8FE4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9504; return;
            }
            0x800E8FE4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E901C } else { 0x800E8FF4 };
            }
            0x800E8FF4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E901C } else { 0x800E9004 };
            }
            0x800E9004 => {
                cyc += 2;
                p.r[31] = 0x800E900C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E900C => {
                cyc += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000472), p.r[3] as u16);
                cur_pc = 0x800E901C;
            }
            0x800E901C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000BB8;
                cur_pc = if b_taken { 0x800E9040 } else { 0x800E902C };
            }
            0x800E902C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E9040 } else { 0x800E903C };
            }
            0x800E903C => {
                cyc += 1;
                p.r[3] = 0x00000258;
                cur_pc = 0x800E9040;
            }
            0x800E9040 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9064 } else { 0x800E905C };
            }
            0x800E905C => {
                cyc += 2;
                p.r[31] = 0x800E9064;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EC890; return;
            }
            0x800E9064 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E90AC } else { 0x800E9080 };
            }
            0x800E9080 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000B4;
                cur_pc = if b_taken { 0x800E90A0 } else { 0x800E9090 };
            }
            0x800E9090 => {
                cyc += 2;
                p.r[31] = 0x800E9098;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9504; return;
            }
            0x800E9098 => {
                cyc += 2;
                cur_pc = 0x800E90AC;
            }
            0x800E90A0 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x0000003D), p.r[2] as u8);
                cur_pc = 0x800E90AC;
            }
            0x800E90AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E90C4 } else { 0x800E90BC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e90bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E90BC => {
                cyc += 2;
                p.r[31] = 0x800E90C4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9674; return;
            }
            0x800E90C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000453)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E90E4 } else { 0x800E90D4 };
            }
            0x800E90D4 => {
                cyc += 2;
                p.r[31] = 0x800E90DC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EC504; return;
            }
            0x800E90DC => {
                cyc += 2;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9440; return;
            }
            0x800E90E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9440; return; }
                cur_pc = 0x800E90F4;
            }
            0x800E90F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E9440; return; }
                cur_pc = 0x800E9104;
            }
            0x800E9104 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E917C } else { 0x800E9114 };
            }
            0x800E9114 => {
                cyc += 26;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000004C4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[16].wrapping_add(0x000004D8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000048A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000494), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000457), 0u32 as u8);
                cur_pc = 0x800E917C;
            }
            0x800E917C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E920C } else { 0x800E918C };
            }
            0x800E918C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E91AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E91AC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E91C0 } else { 0x800E91BC };
            }
            0x800E91BC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E91C0;
            }
            0x800E91C0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E920C } else { 0x800E91CC };
            }
            0x800E91CC => {
                cyc += 2;
                p.r[31] = 0x800E91D4;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E91D4 => {
                cyc += 12;
                p.r[3] = 0x00000008;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(0x000000B4);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E920C } else { 0x800E9204 };
            }
            0x800E9204 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x0000082E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000005E), p.r[2] as u8);
                cur_pc = 0x800E920C;
            }
            0x800E920C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E92EC; return; }
                cur_pc = 0x800E921C;
            }
            0x800E921C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E92EC; return; }
                cur_pc = 0x800E9230;
            }
            0x800E9230 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000014);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9244;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E9244 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800E9260 } else { 0x800E9254 };
            }
            0x800E9254 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E926C;
            }
            0x800E9260 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E926C;
            }
            0x800E926C => {
                cyc += 27;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AA52E;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800E92EC; return; }
                cur_pc = 0x800E92D8;
            }
            0x800E92D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000460)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E92EC } else { 0x800E92E8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e92e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E92E8 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                cur_pc = 0x800E92EC;
            }
            0x800E92EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000448)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9374 } else { 0x800E92FC };
            }
            0x800E92FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9324 } else { 0x800E930C };
            }
            0x800E930C => {
                cyc += 2;
                p.r[31] = 0x800E9314;
                p.cycles = cyc; p.pc = 0x80118B20; return;
            }
            0x800E9314 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E9324 } else { 0x800E9320 };
            }
            0x800E9320 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000045E), 0u32 as u8);
                cur_pc = 0x800E9324;
            }
            0x800E9324 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9364 } else { 0x800E9334 };
            }
            0x800E9334 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800E9364 } else { 0x800E9354 };
            }
            0x800E9354 => {
                cyc += 2;
                p.r[31] = 0x800E935C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9E20; return;
            }
            0x800E935C => {
                cyc += 2;
                cur_pc = 0x800E9428;
            }
            0x800E9364 => {
                cyc += 2;
                p.r[31] = 0x800E936C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EA270; return;
            }
            0x800E936C => {
                cyc += 2;
                cur_pc = 0x800E9428;
            }
            0x800E9374 => {
                cyc += 2;
                p.r[31] = 0x800E937C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EAB50; return;
            }
            0x800E937C => {
                cyc += 2;
                p.r[31] = 0x800E9384;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EB714; return;
            }
            0x800E9384 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000035)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9428 } else { 0x800E9394 };
            }
            0x800E9394 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9428 } else { 0x800E93B0 };
            }
            0x800E93B0 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000520)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9428 } else { 0x800E93D4 };
            }
            0x800E93D4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000D4));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800E9428 } else { 0x800E93E4 };
            }
            0x800E93E4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E9428 } else { 0x800E93F8 };
            }
            0x800E93F8 => {
                cyc += 2;
                p.r[31] = 0x800E9400;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E971C; return;
            }
            0x800E9400 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E9414;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800E9414 => {
                cyc += 2;
                p.r[31] = 0x800E941C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800E941C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E9428;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800E9428 => {
                cyc += 2;
                p.r[31] = 0x800E9430;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EC180; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9430(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9430 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E943C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DD304; return;
            }
            0x800E943C => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800E9440;
            }
            0x800E9440 => {
                cyc += 2;
                p.r[31] = 0x800E9448;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EF5D0; return;
            }
            0x800E9448 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E9454;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EC994; return;
            }
            0x800E9454 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E9460;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E6B78; return;
            }
            0x800E9460 => {
                cyc += 2;
                p.r[31] = 0x800E9468;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800E9468 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800E9490 } else { 0x800E9474 };
            }
            0x800E9474 => {
                cyc += 2;
                p.r[31] = 0x800E947C;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800E947C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E9490 } else { 0x800E9488 };
            }
            0x800E9488 => {
                cyc += 2;
                p.r[31] = 0x800E9490;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F0450; return;
            }
            0x800E9490 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000080)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E94A8 } else { 0x800E94A0 };
            }
            0x800E94A0 => {
                cyc += 2;
                p.r[31] = 0x800E94A8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F39D0; return;
            }
            0x800E94A8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E94B4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5134; return;
            }
            0x800E94B4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E94C0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F0944; return;
            }
            0x800E94C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E94F0 } else { 0x800E94D0 };
            }
            0x800E94D0 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000501)) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800E94F0 } else { 0x800E94E8 };
            }
            0x800E94E8 => {
                cyc += 2;
                p.r[31] = 0x800E94F0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E75F4; return;
            }
            0x800E94F0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9504 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E9550 } else { 0x800E9524 };
            }
            0x800E9524 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9564 } else { 0x800E9534 };
            }
            0x800E9534 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E9564 } else { 0x800E9550 };
            }
            0x800E9550 => {
                cyc += 2;
                p.r[31] = 0x800E9558;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9578; return;
            }
            0x800E9558 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000457), 0u32 as u8);
                cur_pc = 0x800E9564;
            }
            0x800E9564 => {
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

pub fn f_800e9578(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9578 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800E9594;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800EF48C; return;
            }
            0x800E9594 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800E95A0;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800E95A0 => {
                cyc += 2;
                p.r[31] = 0x800E95A8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800E95A8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800E95B4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800E95B4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000083)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E95F4 } else { 0x800E95C4 };
            }
            0x800E95C4 => {
                cyc += 2;
                p.r[31] = 0x800E95CC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EF48C; return;
            }
            0x800E95CC => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800E95D8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F6518; return;
            }
            0x800E95D8 => {
                cyc += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000073C);
                p.r[4] = p.r[16];
                p.r[31] = 0x800E95E8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800E95E8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800E95F4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800E95F4 => {
                cyc += 2;
                p.r[31] = 0x800E95FC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F68D8; return;
            }
            0x800E95FC => {
                cyc += 2;
                p.r[31] = 0x800E9604;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E88C8; return;
            }
            0x800E9604 => {
                cyc += 20;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000045B), p.r[2] as u8);
                p.r[2] = 0x00000800;
                p.w8(p.r[17].wrapping_add(0x00000448), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000457), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000490), p.r[2] as u16);
                p.r[2] = 0x00007FFF;
                p.w16(p.r[17].wrapping_add(0x00000492), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000047E), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x00000456), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000449), 0u32 as u8);
                p.w32(p.r[17].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[17].wrapping_add(0x0000045F), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000003F), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800E965C } else { 0x800E9654 };
            }
            0x800E9654 => {
                cyc += 2;
                p.r[31] = 0x800E965C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800E965C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9674 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800E9688;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E9688 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E96FC } else { 0x800E96B4 };
            }
            0x800E96B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E96FC } else { 0x800E96D0 };
            }
            0x800E96D0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E96FC } else { 0x800E96EC };
            }
            0x800E96EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9708 } else { 0x800E96FC };
            }
            0x800E96FC => {
                cyc += 2;
                p.r[31] = 0x800E9704;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9578; return;
            }
            0x800E9704 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                cur_pc = 0x800E9708;
            }
            0x800E9708 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E971C => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[4].wrapping_add(0x00000448), p.r[2] as u8);
                p.r[2] = 0x00000800;
                p.w8(p.r[4].wrapping_add(0x00000449), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000490), p.r[2] as u16);
                p.r[2] = 0x00007FFF;
                p.w16(p.r[4].wrapping_add(0x00000492), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000047E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000456), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000457), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[4].wrapping_add(0x0000045F), 0u32 as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E97A0; return; }
                cur_pc = 0x800E9764;
            }
            0x800E9764 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.cycles = cyc; p.pc = if b_taken { 0x800E97A0 } else { 0x800E977C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e977c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E977C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E97A0 } else { 0x800E9798 };
            }
            0x800E9798 => {
                cyc += 2;
                p.r[31] = 0x800E97A0;
                p.cycles = cyc; p.pc = 0x800E97B0; return;
            }
            0x800E97A0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E97B0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800E97E4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E97E4 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800E9804 } else { 0x800E97F4 };
            }
            0x800E97F4 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[6] = p.r[4].wrapping_add(0x000006DC);
                p.r[7] = p.r[4].wrapping_add(0x0000014C);
                cur_pc = 0x800E9810;
            }
            0x800E9804 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[6] = p.r[4].wrapping_add(0x0000071C);
                p.r[7] = p.r[4].wrapping_add(0x000004FC);
                cur_pc = 0x800E9810;
            }
            0x800E9810 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[17] != p.r[4];
                p.r[5] = 0x000041A0;
                cur_pc = if b_taken { 0x800E9838 } else { 0x800E9820 };
            }
            0x800E9820 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFA9F7)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[5] = ((p.r[2] as i32) >> 18) as u32;
                cur_pc = 0x800E9838;
            }
            0x800E9838 => {
                cyc += 17;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AA52E;
                p.r[2] = p.r[17] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = p.r16(p.r[6].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[17] = ((p.r[2] as i32) >> 24) as u32;
                cur_pc = if b_taken { 0x800E98B4 } else { 0x800E987C };
            }
            0x800E987C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000520)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x55550000;
                cur_pc = if b_taken { 0x800E98B4 } else { 0x800E98A0 };
            }
            0x800E98A0 => {
                cyc += 5;
                p.r[2] = p.r[2] | 0x5556;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = ((p.r[5] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = p.r[8].wrapping_sub(p.r[2]);
                cur_pc = 0x800E98B4;
            }
            0x800E98B4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9934 } else { 0x800E98C8 };
            }
            0x800E98C8 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800E9934 } else { 0x800E98D0 };
            }
            0x800E98D0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E98EC } else { 0x800E98E0 };
            }
            0x800E98E0 => {
                cyc += 2;
                p.r[31] = 0x800E98E8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9A98; return;
            }
            0x800E98E8 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), p.r[2] as u8);
                cur_pc = 0x800E98EC;
            }
            0x800E98EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E9938; return; }
                cur_pc = 0x800E98FC;
            }
            0x800E98FC => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000468), p.r[17] as u16);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = 0x00000051;
                cur_pc = if b_taken { 0x800E991C } else { 0x800E9908 };
            }
            0x800E9908 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000468), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800E9938; return;
            }
            0x800E991C => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9938; return; }
                cur_pc = 0x800E9924;
            }
            0x800E9924 => {
                cyc += 2;
                p.r[31] = 0x800E992C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E992C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E9938; return;
            }
            0x800E9934 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800E9938; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9938(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9938 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9950 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800E9964;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x800E9A40; return;
            }
            0x800E9964 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9A28 } else { 0x800E9970 };
            }
            0x800E9970 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9984;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E9984 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = if b_taken { 0x800E999C } else { 0x800E9994 };
            }
            0x800E9994 => {
                cyc += 2;
                p.r[3] = p.r[2].wrapping_add(0x0000014C);
                cur_pc = 0x800E99A4;
            }
            0x800E999C => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x0000071C);
                p.r[3] = p.r[2].wrapping_add(0x000004FC);
                cur_pc = 0x800E99A4;
            }
            0x800E99A4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9A2C } else { 0x800E99C0 };
            }
            0x800E99C0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E99DC } else { 0x800E99D8 };
            }
            0x800E99D8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E99DC;
            }
            0x800E99DC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9A2C } else { 0x800E99E8 };
            }
            0x800E99E8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E99F4;
                p.cycles = cyc; p.pc = 0x8011D854; return;
            }
            0x800E99F4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E9A2C } else { 0x800E9A00 };
            }
            0x800E9A00 => {
                cyc += 2;
                p.r[31] = 0x800E9A08;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E971C; return;
            }
            0x800E9A08 => {
                cyc += 8;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000460), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000455), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000468), p.r[2] as u16);
                cur_pc = 0x800E9A2C;
            }
            0x800E9A28 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                cur_pc = 0x800E9A2C;
            }
            0x800E9A2C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9A40 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800E9A54;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800E9A54 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800E9A60 } else { 0x800E9A5C };
            }
            0x800E9A5C => {
                cyc += 1;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000037)) as u32;
                cur_pc = 0x800E9A60;
            }
            0x800E9A60 => {
                cyc += 2;
                p.r[31] = 0x800E9A68;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E9A68 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E9A80 } else { 0x800E9A74 };
            }
            0x800E9A74 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000038)) as u32;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800E9A84; return;
            }
            0x800E9A80 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E9A84; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9a84(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9A84 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9A98 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800E9AB4;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E9AB4 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E9AC8 } else { 0x800E9AC0 };
            }
            0x800E9AC0 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E9B98; return;
            }
            0x800E9AC8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E9AD4;
                p.cycles = cyc; p.pc = 0x8011D854; return;
            }
            0x800E9AD4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9B9C; return; }
                cur_pc = 0x800E9AE0;
            }
            0x800E9AE0 => {
                cyc += 2;
                p.r[31] = 0x800E9AE8;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E9AE8 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E9B3C } else { 0x800E9AF4 };
            }
            0x800E9AF4 => {
                cyc += 2;
                p.r[31] = 0x800E9AFC;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800E9AFC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800E9B14 } else { 0x800E9B04 };
            }
            0x800E9B04 => {
                cyc += 2;
                p.r[31] = 0x800E9B0C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E9B0C => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xF;
                cur_pc = 0x800E9B2C;
            }
            0x800E9B14 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9B8C } else { 0x800E9B20 };
            }
            0x800E9B20 => {
                cyc += 2;
                p.r[31] = 0x800E9B28;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E9B28 => {
                cyc += 1;
                p.r[2] = p.r[2] & 0x7;
                cur_pc = 0x800E9B2C;
            }
            0x800E9B2C => {
                cyc += 4;
                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x800E9B98; return;
            }
            0x800E9B3C => {
                cyc += 2;
                p.r[31] = 0x800E9B44;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800E9B44 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9B9C; return; }
                cur_pc = 0x800E9B50;
            }
            0x800E9B50 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9B9C; return; }
                cur_pc = 0x800E9B64;
            }
            0x800E9B64 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E9B80 } else { 0x800E9B7C };
            }
            0x800E9B7C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E9B80;
            }
            0x800E9B80 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E9B9C; return; }
                cur_pc = 0x800E9B8C;
            }
            0x800E9B8C => {
                cyc += 2;
                p.r[31] = 0x800E9B94;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E9B94 => {
                cyc += 1;
                p.r[17] = p.r[2] & 0x1;
                p.cycles = cyc; p.pc = 0x800E9B98; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9b98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9B98 => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x800E9B9C;
            }
            0x800E9B9C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9BB4 => {
                cyc += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x00000457), p.r[2] as u8);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[19] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800E9CDC } else { 0x800E9C30 };
            }
            0x800E9C30 => {
                cyc += 7;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x800E9C4C;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800E9C4C => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0xFFFFFFFE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E9C70 } else { 0x800E9C68 };
            }
            0x800E9C68 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                cur_pc = 0x800E9CB8;
            }
            0x800E9C70 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0xFFFFFFD8;
                cur_pc = if b_taken { 0x800E9CB4 } else { 0x800E9C88 };
            }
            0x800E9C88 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFB0;
                cur_pc = if b_taken { 0x800E9CB4 } else { 0x800E9C98 };
            }
            0x800E9C98 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0xFFFFFF60;
                cur_pc = if b_taken { 0x800E9CB4 } else { 0x800E9CB0 };
            }
            0x800E9CB0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFF88;
                cur_pc = 0x800E9CB4;
            }
            0x800E9CB4 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x800E9CB8;
            }
            0x800E9CB8 => {
                cyc += 5;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800E9CCC;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E9CCC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                cur_pc = 0x800E9CDC;
            }
            0x800E9CDC => {
                cyc += 8;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[16];
                p.r[31] = 0x800E9CFC;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800E9CFC => {
                cyc += 13;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000005B4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E9D34 } else { 0x800E9D30 };
            }
            0x800E9D30 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E9D30); return;
            }
            0x800E9D34 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E9D4C } else { 0x800E9D40 };
            }
            0x800E9D40 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E9D4C } else { 0x800E9D48 };
            }
            0x800E9D48 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E9D48); return;
            }
            0x800E9D4C => {
                cyc += 8;
                p.r[2] = p.lo;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x800E9D6C;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E9D6C => {
                cyc += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000004F4), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000004F8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000004F4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x000004F8));
                p.r[31] = 0x800E9DA4;
                p.cycles = cyc; p.pc = 0x800E9DF0; return;
            }
            0x800E9DA4 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000482);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000482), p.r[3] as u16);
                p.r[31] = 0x800E9DBC;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E9DBC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[17].wrapping_add(0x00000480);
                p.w16(p.r[17].wrapping_add(0x00000480), p.r[2] as u16);
                p.r[31] = 0x800E9DD0;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E9DD0 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9df0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9DF0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[7].wrapping_sub(p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800E9E08 } else { 0x800E9E04 };
            }
            0x800E9E04 => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x800E9E08;
            }
            0x800E9E08 => {
                cyc += 2;
                p.r[31] = 0x800E9E10;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E9E10 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E9E20 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 5601 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E9E64 } else { 0x800E9E48 };
            }
            0x800E9E48 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 421 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E9FB0; return; }
                cur_pc = 0x800E9E64;
            }
            0x800E9E64 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9E78;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800E9E78 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[2].wrapping_add(0x0000014C);
                cur_pc = if b_taken { 0x800E9E8C } else { 0x800E9E88 };
            }
            0x800E9E88 => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x000004FC);
                cur_pc = 0x800E9E8C;
            }
            0x800E9E8C => {
                cyc += 8;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800E9EBC } else { 0x800E9EAC };
            }
            0x800E9EAC => {
                cyc += 4;
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000008), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800EA258; return;
            }
            0x800E9EBC => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E9EDC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E9EDC => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E9EF8 } else { 0x800E9EF4 };
            }
            0x800E9EF4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E9EF8;
            }
            0x800E9EF8 => {
                cyc += 11;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E9F28 } else { 0x800E9F24 };
            }
            0x800E9F24 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E9F24); return;
            }
            0x800E9F28 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E9F40 } else { 0x800E9F34 };
            }
            0x800E9F34 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E9F40 } else { 0x800E9F3C };
            }
            0x800E9F3C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E9F3C); return;
            }
            0x800E9F40 => {
                cyc += 6;
                p.r[3] = p.lo;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E9F64 } else { 0x800E9F58 };
            }
            0x800E9F58 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E9F84; return;
            }
            0x800E9F64 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E9F7C } else { 0x800E9F70 };
            }
            0x800E9F70 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E9F84; return;
            }
            0x800E9F7C => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800E9F84; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9f84(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E9F84 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA248; return; }
                cur_pc = 0x800E9FA0;
            }
            0x800E9FA0 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EA248; return;
            }
            0x800E9FB0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E9FCC } else { 0x800E9FC8 };
            }
            0x800E9FC8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E9FCC;
            }
            0x800E9FCC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA1DC; return; }
                cur_pc = 0x800E9FD8;
            }
            0x800E9FD8 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[17] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA0A0; return; }
                cur_pc = 0x800E9FEC;
            }
            0x800E9FEC => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA00C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

