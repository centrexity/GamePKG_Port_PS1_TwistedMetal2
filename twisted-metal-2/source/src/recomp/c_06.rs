// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D8E18 {
        if v_pc >= 0x800D8000 && v_pc <= 0x800D81B0 { f_800d8000(p); return; }
        if v_pc >= 0x800D81E4 && v_pc <= 0x800D8404 { f_800d81e4(p); return; }
        if v_pc >= 0x800D8420 && v_pc <= 0x800D85BC { f_800d8420(p); return; }
        if v_pc >= 0x800D85C0 && v_pc <= 0x800D87A8 { f_800d85c0(p); return; }
        if v_pc >= 0x800D87B4 && v_pc <= 0x800D8A88 { f_800d87b4(p); return; }
        if v_pc >= 0x800D8AB0 && v_pc <= 0x800D8D54 { f_800d8ab0(p); return; }
        if v_pc >= 0x800D8D58 && v_pc <= 0x800D8D58 { f_800d8d58(p); return; }
    } else {
        if v_pc >= 0x800D8E18 && v_pc <= 0x800D90E4 { f_800d8e18(p); return; }
        if v_pc >= 0x800D90F4 && v_pc <= 0x800D9360 { f_800d90f4(p); return; }
        if v_pc >= 0x800D93C0 && v_pc <= 0x800D9674 { f_800d93c0(p); return; }
        if v_pc >= 0x800D96D4 && v_pc <= 0x800D9950 { f_800d96d4(p); return; }
        if v_pc >= 0x800D99B0 && v_pc <= 0x800D9C78 { f_800d99b0(p); return; }
        if v_pc >= 0x800D9C88 && v_pc <= 0x800D9F78 { f_800d9c88(p); return; }
        if v_pc >= 0x800D9F84 && v_pc <= 0x800D9FF8 { f_800d9f84(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d8000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D8000 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = 0xFFFFFFFF;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800D8014;
                p.r[7] = p.r[16].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = 0x80150A74; return;
            }
            0x800D8014 => {
                cyc += 8;
                p.r[17] = p.r[2];
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800D80EC } else { 0x800D8034 };
            }
            0x800D8034 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x0000029B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800D80EC } else { 0x800D804C };
            }
            0x800D804C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x0000029C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800D80EC } else { 0x800D8064 };
            }
            0x800D8064 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000CE5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800D80EC } else { 0x800D807C };
            }
            0x800D807C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D80B4 } else { 0x800D8098 };
            }
            0x800D8098 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 441 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D80EC } else { 0x800D80B4 };
            }
            0x800D80B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D80F4 } else { 0x800D80D0 };
            }
            0x800D80D0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3510 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D80F4 } else { 0x800D80EC };
            }
            0x800D80EC => {
                cyc += 2;
                p.w16(p.r[17].wrapping_add(0x0000000A), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000030), 0u32);
                cur_pc = 0x800D80F4;
            }
            0x800D80F4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D81EC; return; }
                cur_pc = 0x800D8104;
            }
            0x800D8104 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800D8130 } else { 0x800D8114 };
            }
            0x800D8114 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[4] = p.r[19];
                cur_pc = 0x800D8130;
            }
            0x800D8130 => {
                cyc += 2;
                p.r[31] = 0x800D8138;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111314; return;
            }
            0x800D8138 => {
                cyc += 2;
                p.r[31] = 0x800D8140;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D8140 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800D8154 } else { 0x800D814C };
            }
            0x800D814C => {
                cyc += 2;
                p.r[31] = 0x800D8154;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112094; return;
            }
            0x800D8154 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800D816C } else { 0x800D8164 };
            }
            0x800D8164 => {
                cyc += 2;
                p.r[31] = 0x800D816C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011270C; return;
            }
            0x800D816C => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.r[31] = 0x800D8178;
                p.r[18] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D8178 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D81EC; return; }
                cur_pc = 0x800D8184;
            }
            0x800D8184 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800D81B0 } else { 0x800D818C };
            }
            0x800D818C => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D81E4; return;
            }
            0x800D81B0 => {
                cyc += 13;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D81E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d81e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D81E4 => {
                cyc += 2;
                p.r[31] = 0x800D81EC;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x800D81EC => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7F18; return; }
                cur_pc = 0x800D81F8;
            }
            0x800D81F8 => {
                cyc += 4;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < 40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x800D7E60; return; }
                cur_pc = 0x800D8208;
            }
            0x800D8208 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D8230 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                p.r[13] = p.r32(p.r[21]);
                p.r[4] = p.r[17];
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.r[6] = p.r[29].wrapping_add(0x00000044);
                p.r[31] = 0x800D827C;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[13]);
                p.cycles = cyc; p.pc = 0x80156614; return;
            }
            0x800D827C => {
                cyc += 2;
                p.r[31] = 0x800D8284;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801555FC; return;
            }
            0x800D8284 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D8290;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.cycles = cyc; p.pc = 0x80155634; return;
            }
            0x800D8290 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D829C;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x800D829C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D82A8;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x800D82A8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000008C));
                p.r[19] = 0x00000000;
                p.r[16] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                cur_pc = if b_taken { 0x800D82C8 } else { 0x800D82BC };
            }
            0x800D82BC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[31] = 0x800D82C8;
                p.cycles = cyc; p.pc = 0x800DC590; return;
            }
            0x800D82C8 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x800D82D4;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80109D58; return;
            }
            0x800D82D4 => {
                cyc += 2;
                p.r[31] = 0x800D82DC;
                p.r[30] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010A7A0; return;
            }
            0x800D82DC => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x800D82E8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801084D8; return;
            }
            0x800D82E8 => {
                cyc += 4;
                p.r[13] = 0x2AAA0000;
                p.r[13] = 0x2AAAAAAB;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[13]);
                p.r[23] = 0x00000000;
                cur_pc = 0x800D82F8;
            }
            0x800D82F8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x800D8708; return; }
                cur_pc = 0x800D8310;
            }
            0x800D8310 => {
                cyc += 20;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181498;
                p.r[17] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[22]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D8360;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x800D8360 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[22]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D83A8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x800D83A8 => {
                cyc += 4;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                let b_taken = (p.r[18] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8708; return; }
                cur_pc = 0x800D83B8;
            }
            0x800D83B8 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8708; return; }
                cur_pc = 0x800D83C0;
            }
            0x800D83C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D8404 } else { 0x800D83D0 };
            }
            0x800D83D0 => {
                cyc += 7;
                p.r[19] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[3] = p.r[3].wrapping_add(0x00000050);
                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8708; return; }
                cur_pc = 0x800D83EC;
            }
            0x800D83EC => {
                cyc += 6;
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[3]);
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000050;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = if (p.r[18] as i32) < 32001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800D8440; return;
            }
            0x800D8404 => {
                cyc += 7;
                p.r[16] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[3] = p.r[3].wrapping_add(0x00000070);
                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = if b_taken { 0x800D8708 } else { 0x800D8420 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8420(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D8420 => {
                cyc += 3;
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[3]);
                p.r[31] = 0x800D842C;
                p.cycles = cyc; p.pc = 0x80144CCC; return;
            }
            0x800D842C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = if (p.r[18] as i32) < 32001 { 1 } else { 0 };
                cur_pc = 0x800D8440;
            }
            0x800D8440 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8708; return; }
                cur_pc = 0x800D8448;
            }
            0x800D8448 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[5] = p.r[2] & 0x1F;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[5].wrapping_add(0x000000DF);
                if b_taken { p.cycles = cyc; p.pc = 0x800D8718; return; }
                cur_pc = 0x800D845C;
            }
            0x800D845C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = ((p.r[4] as i32) >> 1) as u32;
                cur_pc = if b_taken { 0x800D8498 } else { 0x800D846C };
            }
            0x800D846C => {
                cyc += 11;
                p.r[2] = ((p.r[4] as i32) >> 2) as u32;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[4] as u8);
                p.r[4] = p.r[5].wrapping_add(0x000000A3);
                p.w8(p.r[19].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = ((p.r[4] as i32) >> 1) as u32;
                p.w8(p.r[19].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[19].wrapping_add(0x0000000D), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x0000000E), 0u32 as u8);
                cur_pc = 0x800D84BC;
            }
            0x800D8498 => {
                cyc += 9;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000E), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000014), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000015), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000016), p.r[4] as u8);
                cur_pc = 0x800D84BC;
            }
            0x800D84BC => {
                cyc += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x800D84E8 } else { 0x800D84E4 };
            }
            0x800D84E4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D84E4); return;
            }
            0x800D84E8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D8500 } else { 0x800D84F4 };
            }
            0x800D84F4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D8500 } else { 0x800D84FC };
            }
            0x800D84FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D84FC); return;
            }
            0x800D8500 => {
                cyc += 11;
                p.r[6] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x800D8530 } else { 0x800D852C };
            }
            0x800D852C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D852C); return;
            }
            0x800D8530 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D8548 } else { 0x800D853C };
            }
            0x800D853C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D8548 } else { 0x800D8544 };
            }
            0x800D8544 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D8544); return;
            }
            0x800D8548 => {
                cyc += 11;
                p.r[5] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                cur_pc = if b_taken { 0x800D8578 } else { 0x800D8574 };
            }
            0x800D8574 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D8574); return;
            }
            0x800D8578 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D8590 } else { 0x800D8584 };
            }
            0x800D8584 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D8590 } else { 0x800D858C };
            }
            0x800D858C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D858C); return;
            }
            0x800D8590 => {
                cyc += 11;
                p.r[4] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D85C0; return; }
                cur_pc = 0x800D85BC;
            }
            0x800D85BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D85BC); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d85c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D85C0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D85D8 } else { 0x800D85CC };
            }
            0x800D85CC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D85D8 } else { 0x800D85D4 };
            }
            0x800D85D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D85D4); return;
            }
            0x800D85D8 => {
                cyc += 11;
                p.r[3] = p.lo;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[10] = p.r[6].wrapping_add(p.r[7]);
                p.r[2] = p.r[7] << 1;
                p.r[6] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[6] as i32) < (p.r[10] as i32) { 1 } else { 0 };
                p.r[12] = p.r[5].wrapping_add(p.r[8]);
                p.r[9] = p.r[4].wrapping_add(p.r[7]);
                let b_taken = p.r[2] == 0u32;
                p.r[11] = p.r[3].wrapping_add(p.r[8]);
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8604 };
            }
            0x800D8604 => {
                cyc += 4;
                p.r[5] = p.r[7] << 2;
                p.r[2] = if (p.r[10] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 1;
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8614 };
            }
            0x800D8614 => {
                cyc += 4;
                p.r[4] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[8] << 2;
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8624 };
            }
            0x800D8624 => {
                cyc += 3;
                p.r[2] = if (p.r[12] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8630 };
            }
            0x800D8630 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[9] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8638 };
            }
            0x800D8638 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8640 };
            }
            0x800D8640 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[11] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8648 };
            }
            0x800D8648 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D8708 } else { 0x800D8650 };
            }
            0x800D8650 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[12].wrapping_sub(p.r[11]);
                cur_pc = if b_taken { 0x800D8688 } else { 0x800D8660 };
            }
            0x800D8660 => {
                cyc += 10;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = ((p.r[18] as i32) >> 3) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[19];
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[10] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[12] as u16);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[9] as u16);
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[11] as u16);
                p.r[4] = p.r[13].wrapping_add(p.r[4]);
                cur_pc = 0x800D8700;
            }
            0x800D8688 => {
                cyc += 30;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.op_mult(p.r[3], p.r[13]);
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = ((p.r[18] as i32) >> 3) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[13].wrapping_add(p.r[4]);
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[8] = p.hi;
                p.r[6] = p.r[10].wrapping_sub(p.r[9]);
                p.r[5] = p.r[16];
                p.op_mult(p.r[6], p.r[13]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[9] as u16);
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[11] as u16);
                p.r[2] = ((p.r[8] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[10].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[2] = p.r[12].wrapping_add(p.r[3]);
                p.r[3] = p.r[12].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                cur_pc = 0x800D8700;
            }
            0x800D8700 => {
                cyc += 2;
                p.r[31] = 0x800D8708;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800D8708 => {
                cyc += 4;
                p.r[30] = p.r[30].wrapping_add(0x00000001);
                p.r[2] = if (p.r[30] as i32) < 40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x800D82F8; return; }
                cur_pc = 0x800D8718;
            }
            0x800D8718 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000090));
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
            0x800D874C => {
                cyc += 8;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000014C0), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D876C => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800D87A4 } else { 0x800D8778 };
            }
            0x800D8778 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x800D877C;
            }
            0x800D877C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800D87A8 } else { 0x800D8794 };
            }
            0x800D8794 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x0000003C);
                cur_pc = if b_taken { 0x800D877C } else { 0x800D87A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D87A4 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800D87A8;
            }
            0x800D87A8 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d87b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D87B4 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000064), p.r[2]);
                p.r[31] = 0x800D87D4;
                p.cycles = cyc; p.pc = 0x800D7E30; return;
            }
            0x800D87D4 => {
                cyc += 2;
                p.r[31] = 0x800D87DC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800D87DC => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x00000530), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D87F0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[5] = 0x00000080;
                p.r[6] = 0x801A0000;
                p.r[6] = 0x801A5C54;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x800D8820;
            }
            0x800D8820 => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[3] = p.r[6];
                cur_pc = 0x800D8828;
            }
            0x800D8828 => {
                cyc += 48;
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.r[2] = p.r[2] & 0x80;
                p.r[2] = p.r[2] | 0x4;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x00000009;
                p.w8(p.r[3].wrapping_add(0x00000001), p.r[7] as u8);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.w16(p.r[3].wrapping_add(0x00000004), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000006), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] & 0x80;
                p.w8(p.r[3].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0xF8;
                p.r[2] = p.r[2] | 0x4;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0xC7;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2] | 0x80;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                                p.r[2] = p.r[2] & 0xF0;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                                p.r[2] = p.r[2] & 0x8F;
                p.r[2] = p.r[2] | 0x10;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x800D88E8;
            }
            0x800D88E8 => {
                cyc += 10;
                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = 0x0000002E;
                p.w8(p.r[3].wrapping_add(0x00000010), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000011), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000012), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = if (p.r[4] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x800D8828 } else { 0x800D8910 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8910 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x000003D4);
                cur_pc = if b_taken { 0x800D8820 } else { 0x800D8920 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8920 => {
                cyc += 7;
                p.r[17] = 0x00000000;
                p.r[20] = 0x801A0000;
                p.r[20] = 0x801A5B08;
                p.r[19] = 0x801A5C54;
                p.r[16] = 0x801A5B08;
                p.r[18] = 0x00000000;
                p.r[2] = 0x801A5B50;
                cur_pc = 0x800D893C;
            }
            0x800D893C => {
                cyc += 47;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x000000F4), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x000000F6), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x000000F8), p.r[2]);
                p.r[2] = 0x00000012;
                p.w32(p.r[16].wrapping_add(0x000000FC), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000100), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000104), p.r[2]);
                p.r[2] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x0000010A), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000010C), 0u32);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000010C)) as u32;
                                p.r[2] = p.r[2] & 0xE000;
                p.w16(p.r[16].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFB;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0x8007;
                p.w16(p.r[16].wrapping_add(0x0000010E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010F)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[16].wrapping_add(0x0000010F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010D)) as u32;
                                p.r[2] = p.r[2] | 0x20;
                p.w8(p.r[16].wrapping_add(0x0000010D), p.r[2] as u8);
                p.r[2] = 0x00007FFF;
                p.w16(p.r[16].wrapping_add(0x00000108), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000110), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000114), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000118), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000011C), p.r[2]);
                p.r[31] = 0x800D89F8;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x800D89F8 => {
                cyc += 21;
                p.w32(p.r[16].wrapping_add(0x000000F0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r[16].wrapping_add(0x000000F4);
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x000000A8), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x000000AC), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[19] = p.r[19].wrapping_add(0x000003D4);
                p.w32(p.r[2].wrapping_add(0x000000B0), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[18] = p.r[18].wrapping_add(0x000003D4);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x800D8A4C;
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x800D8A4C => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800D893C } else { 0x800D8A58 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8A58 => {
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
            0x800D8A7C => {
                cyc += 3;
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8ACC; return; }
                cur_pc = 0x800D8A88;
            }
            0x800D8A88 => {
                cyc += 10;
                p.r[8] = 0x00000000;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5C54;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D8AB0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8ab0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D8AB0 => {
                cyc += 7;
                p.w8(p.r[3].wrapping_add(0x00000010), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000011), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000012), p.r[7] as u8);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x800D8AB0 } else { 0x800D8ACC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8ACC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D8AD4 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5B08;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000104), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x800D8BA8 } else { 0x800D8B38 };
            }
            0x800D8B38 => {
                cyc += 5;
                p.r[9] = 0x00000001;
                p.r[8] = 0x00000002;
                p.r[7] = 0x00000048;
                p.r[6] = 0x00000024;
                p.r[4] = p.r[16];
                cur_pc = 0x800D8B4C;
            }
            0x800D8B4C => {
                cyc += 23;
                p.r[3] = p.r[16].wrapping_add(p.r[7]);
                p.r[7] = p.r[7].wrapping_add(0x0000006C);
                p.r[2] = p.r[16].wrapping_add(p.r[6]);
                p.w16(p.r[4].wrapping_add(0x00000154), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000156), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000150), p.r[9] as u16);
                p.w16(p.r[4].wrapping_add(0x00000152), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000154), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000156), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000150), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000152), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000154), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000156), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000150), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000152), 0u32 as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x0000006C);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                cur_pc = if b_taken { 0x800D8B4C } else { 0x800D8BA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8BA8 => {
                cyc += 9;
                p.r[2] = 0xFFFFFF38;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800D8BCC;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800D8BCC => {
                cyc += 22;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x800D8CCC } else { 0x800D8C24 };
            }
            0x800D8C24 => {
                cyc += 1;
                p.r[4] = p.r[5] << 1;
                cur_pc = 0x800D8C28;
            }
            0x800D8C28 => {
                cyc += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[4].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[5] << 1;
                cur_pc = if b_taken { 0x800D8C28 } else { 0x800D8CCC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D8CCC => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D8CEC => {
                cyc += 9;
                p.r[7] = p.r[4];
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000040)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[9] = 0x00000000;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 24;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[8] = ((p.r[2] as i32) >> 24) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D90B4; return; }
                cur_pc = 0x800D8D10;
            }
            0x800D8D10 => {
                cyc += 11;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[5] = p.r[9] << 3;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 25) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[5], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D8D40 } else { 0x800D8D3C };
            }
            0x800D8D3C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D8D3C); return;
            }
            0x800D8D40 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8D58; return; }
                cur_pc = 0x800D8D4C;
            }
            0x800D8D4C => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800D8D58; return; }
                cur_pc = 0x800D8D54;
            }
            0x800D8D54 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D8D54); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8d58(p: &mut Psx) {
    match p.pc {
            0x800D8D58 => {
                p.cycles += 48;
                p.r[5] = p.lo;
                p.r[6] = p.r[8] << 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                p.r[6] = p.r[6].wrapping_add(p.r[8]);
                p.r[4] = p.r[6] << 3;
                p.r[5] = p.r[5] << 3;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.pc = 0x800D8E18; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d8e18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D8E18 => {
                cyc += 155;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[4] = p.r[6] << 3;
                p.r[2] = p.r8(p.r[3]) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[4] = p.r[6] << 3;
                p.r[2] = p.r8(p.r[3]) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                let b_taken = (p.r[8] as i32) >= 0;
                cur_pc = if b_taken { 0x800D9098 } else { 0x800D9084 };
            }
            0x800D9084 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[8] = p.r[2].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x800D9098;
            }
            0x800D9098 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D8D10; return; }
                cur_pc = 0x800D90B4;
            }
            0x800D90B4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D90C0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801A0000;
                p.r[16] = 0x801A5B08;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = 0x800D90DC;
            }
            0x800D90DC => {
                cyc += 2;
                p.r[31] = 0x800D90E4;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x800D90E4 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x800D90F4;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d90f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D90F4 => {
                cyc += 16;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0x0000000A;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFFFF1;
                p.w8(p.r[16], p.r[17] as u8);
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D90DC; return; }
                cur_pc = 0x800D9134;
            }
            0x800D9134 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D914C => {
                cyc += 19;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[3] = 0xFFFFFFFF;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[3] as u16);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9198 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = 0x00000000;
                cur_pc = 0x800D91AC;
            }
            0x800D91AC => {
                cyc += 3;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800D91B8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800D91B8 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                cur_pc = if b_taken { 0x800D91AC } else { 0x800D91C8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D91C8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D91DC => {
                cyc += 4;
                p.r[3] = p.r[4];
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 4;
                cur_pc = if b_taken { 0x800D922C } else { 0x800D91EC };
            }
            0x800D91EC => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r[2] << 2;
                cur_pc = 0x800D9204;
            }
            0x800D9204 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800D9230 } else { 0x800D921C };
            }
            0x800D921C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000003D4);
                cur_pc = if b_taken { 0x800D9204 } else { 0x800D922C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D922C => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800D9230;
            }
            0x800D9230 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9238 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000045)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[19].wrapping_add(0x00000045), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000045)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x800D953C; return; }
                cur_pc = 0x800D9278;
            }
            0x800D9278 => {
                cyc += 17;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.w8(p.r[19].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[4] << 1;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000044)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[5].wrapping_add(p.r[4]);
                cur_pc = if b_taken { 0x800D92C0 } else { 0x800D92BC };
            }
            0x800D92BC => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x00000040), 0u32 as u8);
                cur_pc = 0x800D92C0;
            }
            0x800D92C0 => {
                cyc += 39;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[20].wrapping_add(0x00000001);
                p.r[6] = p.r[20];
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[8] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[7] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[20].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.w16(p.r[8].wrapping_add(0x00000156), p.r[5] as u16);
                p.w16(p.r[8].wrapping_add(0x00000152), p.r[6] as u16);
                p.w16(p.r[7].wrapping_add(0x00000156), p.r[4] as u16);
                p.w16(p.r[7].wrapping_add(0x00000152), p.r[5] as u16);
                p.r[5] = p.r[19].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000156), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000152), p.r[4] as u16);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[19].wrapping_add(0x00000041), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D9360 } else { 0x800D935C };
            }
            0x800D935C => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x00000041), 0u32 as u8);
                cur_pc = 0x800D9360;
            }
            0x800D9360 => {
                cyc += 24;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[20] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r[20];
                p.r[2] = p.r[20].wrapping_add(0x00000002);
                p.w16(p.r[8].wrapping_add(0x00000154), p.r[17] as u16);
                p.w16(p.r[8].wrapping_add(0x00000150), p.r[3] as u16);
                p.w16(p.r[7].wrapping_add(0x00000154), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x00000150), p.r[17] as u16);
                p.w16(p.r[5].wrapping_add(0x00000154), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000150), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[18];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D93C0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d93c0(p: &mut Psx) {
    match p.pc {
            0x800D93C0 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0xFFFFFFF8;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[18];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D9440;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x800D9440 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[17];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[18];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D94C0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x800D94C0 => {
                p.cycles += 29;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[6] = p.r[20] << 3;
                p.r[6] = p.r[6].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[6].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[4] = p.r[19];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[6].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000045), p.r[2] as u8);
                p.r[31] = 0x800D9534;
                p.pc = 0x800D8CEC; return;
            }
            0x800D9534 => {
                p.cycles += 2;
                p.pc = 0x800D96D4; return;
            }
            0x800D953C => {
                p.cycles += 14;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[20] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D9574;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x800D9574 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0xFFFFFFF8;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[17];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D95F4;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x800D95F4 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[17];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D9674;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x800D9674 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.pc = 0x800D96D4; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d96d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D96D4 => {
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
            0x800D96F8 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000045), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000041), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000044), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D9750 } else { 0x800D9744 };
            }
            0x800D9744 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                cur_pc = 0x800D9778;
            }
            0x800D9750 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000E;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D9774 } else { 0x800D9768 };
            }
            0x800D9768 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                cur_pc = 0x800D9778;
            }
            0x800D9774 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[4]);
                cur_pc = 0x800D9778;
            }
            0x800D9778 => {
                cyc += 30;
                                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w16(p.r[5].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[6]);
                                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[6]);
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D97FC } else { 0x800D97F0 };
            }
            0x800D97F0 => {
                cyc += 3;
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                cur_pc = 0x800D9804;
            }
            0x800D97FC => {
                cyc += 2;
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                cur_pc = 0x800D9804;
            }
            0x800D9804 => {
                cyc += 2;
                p.r[31] = 0x800D980C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800D980C => {
                cyc += 7;
                p.r[4] = p.r8(p.r[16]) as u32;
                p.r[5] = 0x00000080;
                p.r[6] = 0x00000080;
                p.r[7] = 0x00000080;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800D9828;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D9828 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000046), 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9840 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9860;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x800D9860 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[18] as i32) < 0;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x800D98C0 } else { 0x800D9870 };
            }
            0x800D9870 => {
                cyc += 15;
                p.r[5] = 0x00000080;
                p.r[6] = 0x00000080;
                p.r[16] = p.r[18] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x0000000A;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[17] as u16);
                p.r[31] = 0x800D98AC;
                p.r[7] = 0x00000080;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D98AC => {
                cyc += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[17] as u16);
                p.r[2] = p.r[18];
                cur_pc = 0x800D98C4;
            }
            0x800D98C0 => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x800D98C4;
            }
            0x800D98C4 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D98E0 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9904;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x800D9904 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D99EC; return; }
                cur_pc = 0x800D9914;
            }
            0x800D9914 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000080));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800D9950 } else { 0x800D9924 };
            }
            0x800D9924 => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                cur_pc = 0x800D9950;
            }
            0x800D9950 => {
                cyc += 24;
                p.r[4] = p.r[17];
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000FF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x00000005;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00005B4C), p.r[2] as u8);
                p.r[31] = 0x800D99B0;
                p.r[7] = 0x000000FF;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d99b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D99B0 => {
                cyc += 15;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[2] = p.r[17];
                p.r[3] = 0x00000033;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00005B44), p.r[18]);
                p.r[4] = p.r[4] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[4] as u16);
                cur_pc = 0x800D99EC;
            }
            0x800D99EC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9A08 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[6];
                p.r[6] = p.r[7];
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D9A24;
                p.cycles = cyc; p.pc = 0x800D9F40; return;
            }
            0x800D9A24 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x800D9AD0 } else { 0x800D9A34 };
            }
            0x800D9A34 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000084));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] << 4;
                cur_pc = if b_taken { 0x800D9A70 } else { 0x800D9A44 };
            }
            0x800D9A44 => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                cur_pc = 0x800D9A70;
            }
            0x800D9A70 => {
                cyc += 24;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005BF8));
                p.r[2] = p.r[4];
                p.r[4] = 0x00000096;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[4] as u16);
                p.r[4] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00005B4C), p.r[4] as u8);
                p.r[4] = 0x0000002B;
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[4] as u16);
                cur_pc = 0x800D9AD0;
            }
            0x800D9AD0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9AE0 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800D9B00;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x800D9B00 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = if (p.r[16] as i32) < 50 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D9B18 } else { 0x800D9B10 };
            }
            0x800D9B10 => {
                cyc += 2;
                p.r[2] = p.r[17];
                cur_pc = 0x800D9BD0;
            }
            0x800D9B18 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800D9B40 } else { 0x800D9B20 };
            }
            0x800D9B20 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x0000000F;
                cur_pc = 0x800D9B5C;
            }
            0x800D9B40 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000004;
                cur_pc = 0x800D9B5C;
            }
            0x800D9B5C => {
                cyc += 24;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[3] as u16);
                p.r[4] = p.r[17];
                p.r[5] = 0x00000020;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000006C));
                p.r[6] = 0x00000020;
                p.r[2] = 0x00000032;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.w32(p.r[8].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800D9BBC;
                p.r[7] = 0x0000009F;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D9BBC => {
                cyc += 5;
                p.r[2] = p.r[17];
                p.r[3] = 0x0000000E;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                cur_pc = 0x800D9BD0;
            }
            0x800D9BD0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9BE8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800D9BF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D9F40; return;
            }
            0x800D9BF8 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) < 0;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D9C44 } else { 0x800D9C08 };
            }
            0x800D9C08 => {
                cyc += 4;
                p.r[5] = 0x000000FA;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800D9C18;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D9C18 => {
                cyc += 11;
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x0000000C;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                cur_pc = 0x800D9C44;
            }
            0x800D9C44 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9C5C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9C78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x800D9C78 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x800D9D1C } else { 0x800D9C88 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d9c88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D9C88 => {
                cyc += 26;
                p.r[5] = 0x000000FF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[6] = 0x00000000;
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0x00000025;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[3] as u16);
                p.r[31] = 0x800D9CF0;
                p.r[7] = 0x00000096;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D9CF0 => {
                cyc += 11;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000088));
                p.r[3] = 0x0000003D;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.w32(p.r[5].wrapping_add(0x0000011C), p.r[4]);
                p.r[2] = p.r[17];
                cur_pc = 0x800D9D20;
            }
            0x800D9D1C => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x800D9D20;
            }
            0x800D9D20 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9D38 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9D54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x800D9D54 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800D9E48 } else { 0x800D9D64 };
            }
            0x800D9D64 => {
                cyc += 2;
                p.r[31] = 0x800D9D6C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D9D6C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800D9D98 } else { 0x800D9D78 };
            }
            0x800D9D78 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000063;
                cur_pc = 0x800D9DB4;
            }
            0x800D9D98 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000014;
                cur_pc = 0x800D9DB4;
            }
            0x800D9DB4 => {
                cyc += 27;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[3] as u16);
                p.r[4] = p.r[17];
                p.r[5] = 0x000000FF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[6] = 0x00000000;
                p.r[2] = 0x00000025;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[2] as u16);
                p.r[31] = 0x800D9E20;
                p.r[7] = 0x00000096;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800D9E20 => {
                cyc += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000088));
                p.r[2] = p.r[17];
                p.r[3] = 0x0000003D;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.w32(p.r[5].wrapping_add(0x0000011C), p.r[4]);
                cur_pc = 0x800D9E48;
            }
            0x800D9E48 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9E60 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[10] = 0x80180000;
                p.r[10] = 0x80180A64;
                p.r[2] = p.op_lwl(0x80180A67, p.r[2]);
                p.r[2] = p.op_lwr(0x80180A64, p.r[2]);
                p.r[8] = p.op_lwl(0x80180A6B, p.r[8]);
                p.r[8] = p.op_lwr(0x80180A68, p.r[8]);
                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.op_swl(p.r[29].wrapping_add(0x0000001F), p.r[8]);
                p.op_swr(p.r[29].wrapping_add(0x0000001C), p.r[8]);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800D9EA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x800D9EA4 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                cur_pc = if b_taken { 0x800D9F30 } else { 0x800D9EB4 };
            }
            0x800D9EB4 => {
                cyc += 26;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000007C));
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000064;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[2] as u16);
                p.r[2] = 0x00000031;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[2] as u16);
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x800D9F30 } else { 0x800D9F1C };
            }
            0x800D9F1C => {
                cyc += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[5]);
                cur_pc = 0x800D9F30;
            }
            0x800D9F30 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[4];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D9F40 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D9F78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D91DC; return;
            }
            0x800D9F78 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) < 0;
                p.r[16] = p.r[17] << 4;
                p.cycles = cyc; p.pc = if b_taken { 0x800DA018 } else { 0x800D9F84 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d9f84(p: &mut Psx) {
    match p.pc {
            0x800D9F84 => {
                p.cycles += 19;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5B08;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000068));
                p.r[4] = p.r[16];
                p.r[5] = p.r[18];
                p.r[6] = p.r[19];
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[2] = 0x0000000A;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800D9FD0;
                p.pc = 0x800D96F8; return;
            }
            0x800D9FD0 => {
                p.cycles += 10;
                p.r[4] = p.r[17];
                p.r[2] = 0x00000032;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000096;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[20] as u16);
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[21] as u16);
                p.r[31] = 0x800D9FF8;
                p.pc = 0x800D8AD4; return;
            }
            0x800D9FF8 => {
                p.cycles += 2;
                p.r[31] = 0x800DA000;
                p.r[4] = p.r[16];
                p.pc = 0x800D8CEC; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

