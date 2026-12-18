// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80127084 {
        if v_pc >= 0x80126004 && v_pc <= 0x801262B4 { f_80126004(p); return; }
        if v_pc >= 0x801262F8 && v_pc <= 0x801265BC { f_801262f8(p); return; }
        if v_pc >= 0x801265C4 && v_pc <= 0x80126814 { f_801265c4(p); return; }
        if v_pc >= 0x8012682C && v_pc <= 0x80126AC4 { f_8012682c(p); return; }
        if v_pc >= 0x80126AD0 && v_pc <= 0x80126BF4 { f_80126ad0(p); return; }
        if v_pc >= 0x80126BF8 && v_pc <= 0x80126DD4 { f_80126bf8(p); return; }
        if v_pc >= 0x80126DFC && v_pc <= 0x80126F00 { f_80126dfc(p); return; }
        if v_pc >= 0x80126F08 && v_pc <= 0x8012707C { f_80126f08(p); return; }
    } else {
        if v_pc < 0x801277A8 {
            if v_pc >= 0x80127084 && v_pc <= 0x801272B8 { f_80127084(p); return; }
            if v_pc >= 0x801272C4 && v_pc <= 0x80127468 { f_801272c4(p); return; }
            if v_pc >= 0x80127470 && v_pc <= 0x801275F4 { f_80127470(p); return; }
            if v_pc >= 0x801275FC && v_pc <= 0x8012774C { f_801275fc(p); return; }
        } else {
            if v_pc >= 0x801277A8 && v_pc <= 0x80127940 { f_801277a8(p); return; }
            if v_pc >= 0x80127950 && v_pc <= 0x80127ACC { f_80127950(p); return; }
            if v_pc >= 0x80127AE4 && v_pc <= 0x80127D20 { f_80127ae4(p); return; }
            if v_pc >= 0x80127D2C && v_pc <= 0x80127EA4 { f_80127d2c(p); return; }
            if v_pc >= 0x80127EB0 && v_pc <= 0x80127FE8 { f_80127eb0(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80126004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80126004 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80126058 } else { 0x8012601C };
            }
            0x8012601C => {
                cyc += 15;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58FCE];
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58FCF];
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58FD0];
                p.cycles = cyc; p.pc = 0x801263F4; return;
            }
            0x80126058 => {
                cyc += 2;
                p.r[31] = 0x80126060;
                p.r[17] = 0xA03C0000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126060 => {
                cyc += 12;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 1) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[31] = 0x80126090;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126090 => {
                cyc += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F50));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801260D4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801260D4 => {
                cyc += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F54));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F58));
                p.cycles = cyc; p.pc = 0x801263F4; return;
            }
            0x8012611C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012614C } else { 0x80126134 };
            }
            0x80126134 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80126278 } else { 0x8012614C };
            }
            0x8012614C => {
                cyc += 2;
                p.r[31] = 0x80126154;
                p.r[17] = 0xA03C0000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126154 => {
                cyc += 12;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 1) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[31] = 0x80126184;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126184 => {
                cyc += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F8C));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801261C8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801261C8 => {
                cyc += 44;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F90));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F94));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F98));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F9C));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003FA0));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80126424; return;
            }
            0x80126278 => {
                cyc += 2;
                p.r[31] = 0x80126280;
                p.r[17] = 0xA03C0000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126280 => {
                cyc += 13;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 2) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 1;
                p.r[31] = 0x801262B4;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801262B4 => {
                cyc += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004004));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801262F8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801262f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801262F8 => {
                cyc += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004008));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000400C));
                cur_pc = 0x801263F4;
            }
            0x80126340 => {
                cyc += 2;
                p.r[31] = 0x80126348;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126348 => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80126358 } else { 0x80126354 };
            }
            0x80126354 => {
                cyc += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000007);
                cur_pc = 0x80126358;
            }
            0x80126358 => {
                cyc += 4;
                p.r[19] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r[19] << 3;
                p.r[31] = 0x80126368;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80126368 => {
                cyc += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = 0xA03C1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000407C));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801263B4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801263B4 => {
                cyc += 16;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004080));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004084));
                cur_pc = 0x801263F4;
            }
            0x801263F4 => {
                cyc += 11;
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                cur_pc = 0x80126420;
            }
            0x80126420 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x80126424;
            }
            0x80126424 => {
                cyc += 4;
                p.w8(p.r[18], p.r[19] as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000008), 0u32 as u16);
                p.w8(p.r[18].wrapping_add(0x00000002), 0u32 as u8);
                cur_pc = 0x80126434;
            }
            0x80126434 => {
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
            0x80126454 => {
                cyc += 4;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80190E54;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80126464 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x80127208; return; }
                cur_pc = 0x80126488;
            }
            0x80126488 => {
                cyc += 1;
                p.r[2] = p.r[19] << 4;
                cur_pc = 0x8012648C;
            }
            0x8012648C => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80190E54;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x801264AC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x801264AC => {
                cyc += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 201 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801264EC } else { 0x801264CC };
            }
            0x801264CC => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801264EC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801264EC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012651C } else { 0x80126504 };
            }
            0x80126504 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x801269F4; return; }
                cur_pc = 0x8012651C;
            }
            0x8012651C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x801269F4; return; }
                cur_pc = 0x8012652C;
            }
            0x8012652C => {
                cyc += 8;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8012654C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8012654C => {
                cyc += 27;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x801265BC } else { 0x801265B8 };
            }
            0x801265B8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x801265BC;
            }
            0x801265BC => {
                cyc += 2;
                p.r[31] = 0x801265C4;
                p.r[5] = p.r[3];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801265c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801265C4 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x801265E4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x801265E4 => {
                cyc += 8;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126608 } else { 0x80126604 };
            }
            0x80126604 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126608;
            }
            0x80126608 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801269F4; return; }
                cur_pc = 0x80126614;
            }
            0x80126614 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126630 } else { 0x8012662C };
            }
            0x8012662C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126630;
            }
            0x80126630 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801269F4; return; }
                cur_pc = 0x8012663C;
            }
            0x8012663C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] ^ 0x1;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x80126654;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80126654 => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80127208; return; }
                cur_pc = 0x80126664;
            }
            0x80126664 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF5F8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012667C => {
                cyc += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DB8));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DBC));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x8012673C;
            }
            0x8012673C => {
                cyc += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC0));
                p.cycles = cyc; p.pc = 0x801269D4; return;
            }
            0x80126754 => {
                cyc += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E48));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E4C));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x80126814;
            }
            0x80126814 => {
                cyc += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E50));
                p.cycles = cyc; p.pc = 0x801269D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012682c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012682C => {
                cyc += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ECC));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED0));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x801268EC;
            }
            0x801268EC => {
                cyc += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED4));
                cur_pc = 0x801269D4;
            }
            0x80126904 => {
                cyc += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F8C));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F90));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x801269C4;
            }
            0x801269C4 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F94));
                cur_pc = 0x801269D4;
            }
            0x801269D4 => {
                cyc += 2;
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x801269DC;
            }
            0x801269DC => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                cur_pc = 0x801269F4;
            }
            0x801269F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80127060; return; }
                cur_pc = 0x80126A04;
            }
            0x80126A04 => {
                cyc += 2;
                p.r[31] = 0x80126A0C;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80126A0C => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x80126DB4; return; }
                cur_pc = 0x80126A18;
            }
            0x80126A18 => {
                cyc += 2;
                p.r[31] = 0x80126A20;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8011CA40; return;
            }
            0x80126A20 => {
                cyc += 10;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80126A4C } else { 0x80126A48 };
            }
            0x80126A48 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80126A4C;
            }
            0x80126A4C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126A5C } else { 0x80126A58 };
            }
            0x80126A58 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126A5C;
            }
            0x80126A5C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126A6C } else { 0x80126A68 };
            }
            0x80126A68 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126A6C;
            }
            0x80126A6C => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80126AA8 } else { 0x80126A78 };
            }
            0x80126A78 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126A94 } else { 0x80126A90 };
            }
            0x80126A90 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126A94;
            }
            0x80126A94 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80126B54; return; }
                cur_pc = 0x80126AA0;
            }
            0x80126AA0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80126AD0; return;
            }
            0x80126AA8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126AC4 } else { 0x80126AC0 };
            }
            0x80126AC0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126AC4;
            }
            0x80126AC4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80126B54 } else { 0x80126AD0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126ad0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80126AD0 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126AF4 } else { 0x80126AF0 };
            }
            0x80126AF0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126AF4;
            }
            0x80126AF4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126B04 } else { 0x80126B00 };
            }
            0x80126B00 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126B04;
            }
            0x80126B04 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80126B20 } else { 0x80126B10 };
            }
            0x80126B10 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80126B30;
            }
            0x80126B20 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80126B30;
            }
            0x80126B30 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126B3C } else { 0x80126B38 };
            }
            0x80126B38 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126B3C;
            }
            0x80126B3C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80126B84 } else { 0x80126B4C };
            }
            0x80126B4C => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80126A04; return;
            }
            0x80126B54 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126B74 } else { 0x80126B70 };
            }
            0x80126B70 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126B74;
            }
            0x80126B74 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80126DAC; return; }
                cur_pc = 0x80126B84;
            }
            0x80126B84 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80126BF8; return; }
                cur_pc = 0x80126B9C;
            }
            0x80126B9C => {
                cyc += 2;
                p.r[31] = 0x80126BA4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80126BA4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80126BC0 } else { 0x80126BAC };
            }
            0x80126BAC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126BB8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80126BB8 => {
                cyc += 2;
                cur_pc = 0x80126BD0;
            }
            0x80126BC0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x80126BD0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80126BD0 => {
                cyc += 2;
                p.r[31] = 0x80126BD8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80126BD8 => {
                cyc += 2;
                p.r[31] = 0x80126BE0;
                p.r[16] = p.r[2] << 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80126BE0 => {
                cyc += 5;
                p.r[4] = 0x00000019;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80126BF4;
                p.r[7] = 0x00000032;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80126BF4 => {
                cyc += 1;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80126BF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126bf8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80126BF8 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80126C08;
                p.r[7] = 0x0000002D;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80126C08 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.r[31] = 0x80126C20;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80126C20 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126C3C } else { 0x80126C38 };
            }
            0x80126C38 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x80126C3C;
            }
            0x80126C3C => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80126C50;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80126C50 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[2].wrapping_add(0x00000080);
                p.r[31] = 0x80126C60;
                p.r[6] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80126C60 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x00000002;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80126C80;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80126C80 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126CA4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80119530; return;
            }
            0x80126CA4 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001E8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001E8), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0x0000000A;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80126DAC } else { 0x80126CCC };
            }
            0x80126CCC => {
                cyc += 2;
                p.r[31] = 0x80126CD4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80126CD4 => {
                cyc += 13;
                p.r[5] = p.r[2];
                p.r[3] = p.r16(p.r[5].wrapping_add(0x000007EC)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000007EA)) as u32;
                p.r[4] = p.r16(p.r[5].wrapping_add(0x000007DA)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x80126D10 } else { 0x80126D08 };
            }
            0x80126D08 => {
                cyc += 2;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                cur_pc = 0x80126D14;
            }
            0x80126D10 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x00000005);
                cur_pc = 0x80126D14;
            }
            0x80126D14 => {
                cyc += 22;
                p.w16(p.r[5].wrapping_add(0x000007DA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000001F0));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x000001F0), p.r[3]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80126D78 } else { 0x80126D6C };
            }
            0x80126D6C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000001F0));
                cur_pc = 0x80126D88;
            }
            0x80126D78 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x80126D88;
            }
            0x80126D88 => {
                cyc += 4;
                p.w32(p.r[5].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = 0x00000022;
                p.r[31] = 0x80126D98;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x80126D98 => {
                cyc += 5;
                p.r[4] = 0x00000018;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80126DAC;
                p.r[7] = 0x00000041;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80126DAC => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80126A04; return;
            }
            0x80126DB4 => {
                cyc += 1;
                p.r[18] = 0x00000000;
                cur_pc = 0x80126DB8;
            }
            0x80126DB8 => {
                cyc += 2;
                p.r[31] = 0x80126DC0;
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x80126DC0 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x80127060; return; }
                cur_pc = 0x80126DCC;
            }
            0x80126DCC => {
                cyc += 2;
                p.r[31] = 0x80126DD4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8011CA98; return;
            }
            0x80126DD4 => {
                cyc += 10;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80126E00 } else { 0x80126DFC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126dfc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80126DFC => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80126E00;
            }
            0x80126E00 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126E10 } else { 0x80126E0C };
            }
            0x80126E0C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126E10;
            }
            0x80126E10 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126E20 } else { 0x80126E1C };
            }
            0x80126E1C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126E20;
            }
            0x80126E20 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80126E5C } else { 0x80126E2C };
            }
            0x80126E2C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126E48 } else { 0x80126E44 };
            }
            0x80126E44 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126E48;
            }
            0x80126E48 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80126F08; return; }
                cur_pc = 0x80126E54;
            }
            0x80126E54 => {
                cyc += 2;
                cur_pc = 0x80126E84;
            }
            0x80126E5C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126E78 } else { 0x80126E74 };
            }
            0x80126E74 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126E78;
            }
            0x80126E78 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80126F08; return; }
                cur_pc = 0x80126E84;
            }
            0x80126E84 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126EA8 } else { 0x80126EA4 };
            }
            0x80126EA4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126EA8;
            }
            0x80126EA8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126EB8 } else { 0x80126EB4 };
            }
            0x80126EB4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126EB8;
            }
            0x80126EB8 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80126ED4 } else { 0x80126EC4 };
            }
            0x80126EC4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80126EE4;
            }
            0x80126ED4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80126EE4;
            }
            0x80126EE4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80126EF0 } else { 0x80126EEC };
            }
            0x80126EEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80126EF0;
            }
            0x80126EF0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80126F38; return; }
                cur_pc = 0x80126F00;
            }
            0x80126F00 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80126DB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126f08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80126F08 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80126F28 } else { 0x80126F24 };
            }
            0x80126F24 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80126F28;
            }
            0x80126F28 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80127058 } else { 0x80126F38 };
            }
            0x80126F38 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80126FAC } else { 0x80126F50 };
            }
            0x80126F50 => {
                cyc += 2;
                p.r[31] = 0x80126F58;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80126F58 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80126F74 } else { 0x80126F60 };
            }
            0x80126F60 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126F6C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80126F6C => {
                cyc += 2;
                cur_pc = 0x80126F84;
            }
            0x80126F74 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x80126F84;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80126F84 => {
                cyc += 2;
                p.r[31] = 0x80126F8C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80126F8C => {
                cyc += 2;
                p.r[31] = 0x80126F94;
                p.r[16] = p.r[2] << 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80126F94 => {
                cyc += 5;
                p.r[4] = 0x00000019;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80126FA8;
                p.r[7] = 0x00000032;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80126FA8 => {
                cyc += 1;
                p.r[4] = p.r[18];
                cur_pc = 0x80126FAC;
            }
            0x80126FAC => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.r[31] = 0x80126FC0;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80126FC0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80126FDC } else { 0x80126FD8 };
            }
            0x80126FD8 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x80126FDC;
            }
            0x80126FDC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80126FEC;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80126FEC => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[2].wrapping_add(0x00000080);
                p.r[31] = 0x80126FFC;
                p.r[6] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80126FFC => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x00000002;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012701C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8012701C => {
                cyc += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80127040;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80119530; return;
            }
            0x80127040 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x80127058;
            }
            0x80127058 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80126DB8; return;
            }
            0x80127060 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[16] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801271B0; return; }
                cur_pc = 0x8012707C;
            }
            0x8012707C => {
                cyc += 2;
                p.r[31] = 0x80127084;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127084(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127084 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801270BC } else { 0x80127090 };
            }
            0x80127090 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x801270BC } else { 0x801270A8 };
            }
            0x801270A8 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                cur_pc = 0x801270EC;
            }
            0x801270BC => {
                cyc += 12;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[31] = 0x801270EC;
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801270EC => {
                cyc += 20;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8012713C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8012713C => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80127188 } else { 0x80127148 };
            }
            0x80127148 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80127188 } else { 0x80127160 };
            }
            0x80127160 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0x0000000A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80127188 } else { 0x80127178 };
            }
            0x80127178 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x80163F44;
                p.r[31] = 0x80127188;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119174; return;
            }
            0x80127188 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x801271B0 } else { 0x801271AC };
            }
            0x801271AC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x801271B0;
            }
            0x801271B0 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801271F4 } else { 0x801271C8 };
            }
            0x801271C8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801271F4 } else { 0x801271EC };
            }
            0x801271EC => {
                cyc += 2;
                p.r[31] = 0x801271F4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x801259A4; return;
            }
            0x801271F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x8012648C; return; }
                cur_pc = 0x80127208;
            }
            0x80127208 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80127228 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80190E54;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80127380; return; }
                cur_pc = 0x80127260;
            }
            0x80127260 => {
                cyc += 6;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8012727C } else { 0x80127278 };
            }
            0x80127278 => {
                cyc += 1;
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x8012727C;
            }
            0x8012727C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[5]);
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x8012728C;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8012728C => {
                cyc += 7;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x80127304; return; }
                cur_pc = 0x801272A8;
            }
            0x801272A8 => {
                cyc += 2;
                p.r[31] = 0x801272B0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801272B0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801272CC; return; }
                cur_pc = 0x801272B8;
            }
            0x801272B8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x801272C4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801272c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801272C4 => {
                cyc += 2;
                cur_pc = 0x801272DC;
            }
            0x801272CC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x801272DC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801272DC => {
                cyc += 2;
                p.r[31] = 0x801272E4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801272E4 => {
                cyc += 2;
                p.r[31] = 0x801272EC;
                p.r[16] = p.r[2] << 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801272EC => {
                cyc += 5;
                p.r[4] = 0x00000019;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127300;
                p.r[7] = 0x00000032;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127300 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = 0x80127304;
            }
            0x80127304 => {
                cyc += 8;
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000019;
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80127324;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80127324 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x00000002;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80127344;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80127344 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80127368;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80119530; return;
            }
            0x80127368 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x80127380;
            }
            0x80127380 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80127398 => {
                cyc += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000014;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 16, p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64370, 0, p.r[2] as u16);
                p.r[2] = 0xFFFFB848;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64372, p.r[2]);
                p.r[2] = 0x000032F0;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64373, p.r[2]);
                p.r[2] = 0x00000730;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80190000;
                p.w8_ram(0x6436E, 0, 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x6436E, 8, 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 0, 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64371, p.r[4]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64374, p.r[2]);
                p.r[31] = 0x80127404;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127404 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80127420 } else { 0x80127410 };
            }
            0x80127410 => {
                cyc += 2;
                p.r[31] = 0x80127418;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127418 => {
                cyc += 2;
                cur_pc = 0x8012742C;
            }
            0x80127420 => {
                cyc += 2;
                p.r[31] = 0x80127428;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127428 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8012742C;
            }
            0x8012742C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80127438 } else { 0x80127434 };
            }
            0x80127434 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x80127438;
            }
            0x80127438 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64375, 0, p.r[2] as u16);
                p.r[31] = 0x8012744C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012744C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80127468 } else { 0x80127458 };
            }
            0x80127458 => {
                cyc += 2;
                p.r[31] = 0x80127460;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127460 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80127474; return;
            }
            0x80127468 => {
                cyc += 2;
                p.r[31] = 0x80127470;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127470(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127470 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80127474;
            }
            0x80127474 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80127480 } else { 0x8012747C };
            }
            0x8012747C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x80127480;
            }
            0x80127480 => {
                cyc += 16;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64375, 16, p.r[2] as u16);
                p.r[2] = 0x00000FFF;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64376, 0, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64377, 0, 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64377, 16, 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64378, 0, 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801274C0 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = 0x80190DB8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = (p.ram[0x6436E] as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80127734; return; }
                cur_pc = 0x801274E8;
            }
            0x801274E8 => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x6436E] >> 8) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80127734; return; }
                cur_pc = 0x801274FC;
            }
            0x801274FC => {
                cyc += 10;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x6436F] & 0xFFFF;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 0, p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[17].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8012753C } else { 0x80127524 };
            }
            0x80127524 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127530;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127530 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012753C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x8012753C => {
                cyc += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x6436F] >> 16;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 16, p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80127570 } else { 0x80127568 };
            }
            0x80127568 => {
                cyc += 2;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 16, p.r[2] as u16);
                cur_pc = 0x80127570;
            }
            0x80127570 => {
                cyc += 2;
                p.r[31] = 0x80127578;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127578 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = ((p.ram[0x6436F] >> 16) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80127594 } else { 0x80127590 };
            }
            0x80127590 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80127590); return;
            }
            0x80127594 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801275AC } else { 0x801275A0 };
            }
            0x801275A0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801275AC } else { 0x801275A8 };
            }
            0x801275A8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801275A8); return;
            }
            0x801275AC => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x80127610; return; }
                cur_pc = 0x801275BC;
            }
            0x801275BC => {
                cyc += 4;
                p.r[5] = 0x0000000C;
                p.r[6] = 0x0000000C;
                p.r[31] = 0x801275CC;
                p.r[7] = 0x00000029;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x801275CC => {
                cyc += 2;
                p.r[31] = 0x801275D4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801275D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801275FC; return; }
                cur_pc = 0x801275E0;
            }
            0x801275E0 => {
                cyc += 2;
                p.r[31] = 0x801275E8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x801275E8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801275F4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x801275F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80127610; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801275fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801275FC => {
                cyc += 2;
                p.r[31] = 0x80127604;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127604 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127610;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x80127610 => {
                cyc += 7;
                p.r[17] = 0x80190000;
                p.r[17] = 0x80190DBC;
                p.r[3] = (p.ram[0x6436F] as i16 as i32) as u32;
                p.r[2] = (p.ram[0x64370] as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                cur_pc = if b_taken { 0x801276B0 } else { 0x8012762C };
            }
            0x8012762C => {
                cyc += 5;
                p.r[4] = 0x00000005;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80127640;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x80127640 => {
                cyc += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000000C);
                p.r[4] = p.r[16];
                p.r[31] = 0x80127650;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127650 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012765C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x8012765C => {
                cyc += 13;
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64371];
                p.r[5] = p.r[16];
                p.r[6] = p.r[17].wrapping_add(0x00000018);
                p.r[7] = p.r[17].wrapping_add(0x00000020);
                p.r[2] = 0x00000028;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80127690;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x80127690 => {
                cyc += 5;
                p.r[5] = 0x80190000;
                p.r[5] = ((p.ram[0x6436E] >> 16) as i16 as i32) as u32;
                p.r[4] = 0x000001FC;
                p.r[31] = 0x801276A4;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801276A4 => {
                cyc += 3;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[17]) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                cur_pc = 0x801276B0;
            }
            0x801276B0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80127734 } else { 0x801276B8 };
            }
            0x801276B8 => {
                cyc += 2;
                p.r[31] = 0x801276C0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801276C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x801276D8 } else { 0x801276C8 };
            }
            0x801276C8 => {
                cyc += 2;
                p.r[31] = 0x801276D0;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801276D0 => {
                cyc += 2;
                cur_pc = 0x801276E0;
            }
            0x801276D8 => {
                cyc += 2;
                p.r[31] = 0x801276E0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801276E0 => {
                cyc += 2;
                p.r[31] = 0x801276E8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801276E8 => {
                cyc += 2;
                p.r[31] = 0x801276F0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801276F0 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127704;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127704 => {
                cyc += 2;
                p.r[31] = 0x8012770C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8012770C => {
                cyc += 2;
                p.r[31] = 0x80127714;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80127714 => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127728;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127728 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.w8_ram(0x6436E, 8, p.r[2] as u8);
                cur_pc = 0x80127734;
            }
            0x80127734 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012774C => {
                cyc += 23;
                p.r[2] = 0x00000014;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437B, 0, p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437B, 16, p.r[2] as u16);
                p.r[2] = 0x00003FF8;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6437C, p.r[2]);
                p.r[2] = 0x00004D50;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6437D, p.r[2]);
                p.r[2] = 0x000015E0;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64379, 0, 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x64379, 8, 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437A, 16, 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x6437E, p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801277a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801277A8 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = 0x80190DE4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[2] = (p.ram[0x64379] as i8 as i32) as u32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180BC0;
                p.r[3] = p.op_lwl(0x80180BC3, p.r[3]);
                p.r[3] = p.op_lwr(0x80180BC0, p.r[3]);
                p.r[4] = p.op_lwl(0x80180BC7, p.r[4]);
                p.r[4] = p.op_lwr(0x80180BC4, p.r[4]);
                p.op_swl(p.r[29].wrapping_add(0x0000002B), p.r[3]);
                p.op_swr(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.op_swl(p.r[29].wrapping_add(0x0000002F), p.r[4]);
                p.op_swr(p.r[29].wrapping_add(0x0000002C), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80127ACC; return; }
                cur_pc = 0x801277F4;
            }
            0x801277F4 => {
                cyc += 6;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x64379] >> 8) as i8 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80127ACC; return; }
                cur_pc = 0x8012780C;
            }
            0x8012780C => {
                cyc += 10;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x6437A] >> 16;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437A, 16, p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[17].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8012784C } else { 0x80127834 };
            }
            0x80127834 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127840;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127840 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012784C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x8012784C => {
                cyc += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x6437B] & 0xFFFF;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437B, 0, p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80127880 } else { 0x80127878 };
            }
            0x80127878 => {
                cyc += 2;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437B, 0, p.r[2] as u16);
                cur_pc = 0x80127880;
            }
            0x80127880 => {
                cyc += 2;
                p.r[31] = 0x80127888;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127888 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = (p.ram[0x6437B] as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801278A4 } else { 0x801278A0 };
            }
            0x801278A0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801278A0); return;
            }
            0x801278A4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801278BC } else { 0x801278B0 };
            }
            0x801278B0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801278BC } else { 0x801278B8 };
            }
            0x801278B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801278B8); return;
            }
            0x801278BC => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x80127920 } else { 0x801278CC };
            }
            0x801278CC => {
                cyc += 4;
                p.r[5] = 0x00000014;
                p.r[6] = 0x00000014;
                p.r[31] = 0x801278DC;
                p.r[7] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x801278DC => {
                cyc += 2;
                p.r[31] = 0x801278E4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801278E4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8012790C } else { 0x801278F0 };
            }
            0x801278F0 => {
                cyc += 2;
                p.r[31] = 0x801278F8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x801278F8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127904;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x80127904 => {
                cyc += 2;
                cur_pc = 0x80127920;
            }
            0x8012790C => {
                cyc += 2;
                p.r[31] = 0x80127914;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127914 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127920;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x80127920 => {
                cyc += 8;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80190DEA;
                p.r[3] = ((p.ram[0x6437A] >> 16) as i16 as i32) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x6437B] >> 16) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x80127ACC; return; }
                cur_pc = 0x80127940;
            }
            0x80127940 => {
                cyc += 4;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80127950;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127950(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127950 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000006);
                p.r[4] = p.r[16];
                p.r[31] = 0x80127960;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127960 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012796C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x8012796C => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x64379] >> 8) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x000001FD;
                cur_pc = if b_taken { 0x80127A30 } else { 0x80127980 };
            }
            0x80127980 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = ((p.ram[0x64379] >> 16) as i16 as i32) as u32;
                p.r[31] = 0x80127990;
                p.cycles = cyc; p.pc = 0x80124EDC; return;
            }
            0x80127990 => {
                cyc += 6;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000001;
                cur_pc = if b_taken { 0x80127A00 } else { 0x801279A8 };
            }
            0x801279A8 => {
                cyc += 21;
                p.r[2] = 0x00000002;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = ((p.ram[0x64379] >> 16) as i16 as i32) as u32;
                p.r[4] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[7] = 0x00000000;
                p.r[2] = 0x0000003C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000B4;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80190000;
                p.r[2] = 0x801909D8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[5] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x801279FC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x801279FC => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x80127A00;
            }
            0x80127A00 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[16] as u8);
                p.r[5] = 0x80190000;
                p.r[5] = ((p.ram[0x64379] >> 16) as i16 as i32) as u32;
                p.r[4] = 0x00000207;
                p.r[31] = 0x80127A18;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80127A18 => {
                cyc += 2;
                p.r[31] = 0x80127A20;
                p.cycles = cyc; p.pc = 0x8012774C; return;
            }
            0x80127A20 => {
                cyc += 4;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64379, 8, p.r[16] as u8);
                cur_pc = 0x80127A4C;
            }
            0x80127A30 => {
                cyc += 4;
                p.r[5] = 0x80190000;
                p.r[5] = (p.ram[0x6437A] as i16 as i32) as u32;
                p.r[31] = 0x80127A40;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80127A40 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64379, 8, p.r[2] as u8);
                cur_pc = 0x80127A4C;
            }
            0x80127A4C => {
                cyc += 2;
                p.r[31] = 0x80127A54;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80127A54 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80127A74 } else { 0x80127A5C };
            }
            0x80127A5C => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80190DF0;
                p.r[31] = 0x80127A6C;
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80127A6C => {
                cyc += 2;
                cur_pc = 0x80127A84;
            }
            0x80127A74 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80190DF0;
                p.r[31] = 0x80127A84;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80127A84 => {
                cyc += 2;
                p.r[31] = 0x80127A8C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80127A8C => {
                cyc += 2;
                p.r[31] = 0x80127A94;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80127A94 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127AA8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127AA8 => {
                cyc += 2;
                p.r[31] = 0x80127AB0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80127AB0 => {
                cyc += 2;
                p.r[31] = 0x80127AB8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80127AB8 => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127ACC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127ACC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127ae4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127AE4 => {
                cyc += 36;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000DFC), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000DFD), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E00), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E04), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E08), p.r[4]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000DFE), p.r[2] as u16);
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000F70;
                cur_pc = if b_taken { 0x80127BA0 } else { 0x80127B74 };
            }
            0x80127B74 => {
                cyc += 11;
                p.r[2] = 0x00000F40;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6438E, p.r[2]);
                p.r[2] = 0x00000EE8;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6438F, p.r[2]);
                p.r[2] = 0x000002A8;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64390, p.r[2]);
                cur_pc = 0x80127BCC;
            }
            0x80127BA0 => {
                cyc += 11;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[2]);
                p.r[2] = 0xFFFFF008;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E10), p.r[2]);
                p.r[2] = 0x000002A8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E14), p.r[2]);
                cur_pc = 0x80127BCC;
            }
            0x80127BCC => {
                cyc += 2;
                p.r[31] = 0x80127BD4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127BD4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80127BF0 } else { 0x80127BE0 };
            }
            0x80127BE0 => {
                cyc += 2;
                p.r[31] = 0x80127BE8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127BE8 => {
                cyc += 2;
                p.r[3] = p.r[2];
                cur_pc = 0x80127BFC;
            }
            0x80127BF0 => {
                cyc += 2;
                p.r[31] = 0x80127BF8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127BF8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80127BFC;
            }
            0x80127BFC => {
                cyc += 6;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2] << 2;
                cur_pc = if b_taken { 0x80127C18 } else { 0x80127C14 };
            }
            0x80127C14 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                cur_pc = 0x80127C18;
            }
            0x80127C18 => {
                cyc += 6;
                p.r[2] = ((p.r[3] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000E18), p.r[2] as u16);
                p.r[31] = 0x80127C30;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127C30 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80127C4C } else { 0x80127C3C };
            }
            0x80127C3C => {
                cyc += 2;
                p.r[31] = 0x80127C44;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127C44 => {
                cyc += 2;
                p.r[3] = p.r[2];
                cur_pc = 0x80127C58;
            }
            0x80127C4C => {
                cyc += 2;
                p.r[31] = 0x80127C54;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127C54 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80127C58;
            }
            0x80127C58 => {
                cyc += 6;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2] << 2;
                cur_pc = if b_taken { 0x80127C74 } else { 0x80127C70 };
            }
            0x80127C70 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                cur_pc = 0x80127C74;
            }
            0x80127C74 => {
                cyc += 27;
                p.r[2] = ((p.r[3] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000E1A), p.r[2] as u16);
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000FFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E1C), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E20), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E22), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E24), 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80127CE0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x80127D0C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x80127D0C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80127D30; return; }
                cur_pc = 0x80127D18;
            }
            0x80127D18 => {
                cyc += 2;
                p.r[31] = 0x80127D20;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x80127D20 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80127E2C } else { 0x80127D2C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127d2c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127D2C => {
                cyc += 1;
                p.r[20] = 0x00000000;
                cur_pc = 0x80127D30;
            }
            0x80127D30 => {
                cyc += 4;
                p.r[17] = 0x80190000;
                p.r[17] = 0x80190DFD;
                p.r[19] = 0x80190DFC;
                p.r[18] = 0x00000000;
                cur_pc = 0x80127D40;
            }
            0x80127D40 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[19]) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80127E0C } else { 0x80127D50 };
            }
            0x80127D50 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[17]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000005;
                cur_pc = if b_taken { 0x80127E0C } else { 0x80127D60 };
            }
            0x80127D60 => {
                cyc += 4;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80127D70;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x80127D70 => {
                cyc += 6;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80190E0C;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[31] = 0x80127D88;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127D88 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127D94;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x80127D94 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[4] = 0x000001FE;
                p.r[31] = 0x80127DAC;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80127DAC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127DB8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80127DB8 => {
                cyc += 2;
                p.r[31] = 0x80127DC0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80127DC0 => {
                cyc += 2;
                p.r[31] = 0x80127DC8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80127DC8 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127DDC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127DDC => {
                cyc += 2;
                p.r[31] = 0x80127DE4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80127DE4 => {
                cyc += 2;
                p.r[31] = 0x80127DEC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80127DEC => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80127E00;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80127E00 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.w8(p.r[19], 0u32 as u8);
                p.w8(p.r[17], p.r[2] as u8);
                cur_pc = 0x80127E0C;
            }
            0x80127E0C => {
                cyc += 6;
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                cur_pc = if b_taken { 0x80127D40 } else { 0x80127E24 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80127E24 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128100; return;
            }
            0x80127E2C => {
                cyc += 8;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80190DFC;
                p.r[23] = 0x80190E20;
                p.r[20] = 0x80190DFD;
                p.r[19] = 0x80190DFC;
                p.r[21] = 0x80190E0C;
                p.r[18] = 0x80190E0C;
                p.r[22] = 0x80190DFC;
                cur_pc = 0x80127E4C;
            }
            0x80127E4C => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[19]) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801280DC; return; }
                cur_pc = 0x80127E5C;
            }
            0x80127E5C => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[20]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801280DC; return; }
                cur_pc = 0x80127E6C;
            }
            0x80127E6C => {
                cyc += 12;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000E00)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[22].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x80127EB0; return; }
                cur_pc = 0x80127E9C;
            }
            0x80127E9C => {
                cyc += 2;
                p.r[31] = 0x80127EA4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127EA4 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80127EB0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127eb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80127EB0 => {
                cyc += 13;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000E02)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x80127EF0 } else { 0x80127EE4 };
            }
            0x80127EE4 => {
                cyc += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[2] as u16);
                cur_pc = 0x80127EF0;
            }
            0x80127EF0 => {
                cyc += 2;
                p.r[31] = 0x80127EF8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127EF8 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E02)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80127F18 } else { 0x80127F14 };
            }
            0x80127F14 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80127F14); return;
            }
            0x80127F18 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80127F30 } else { 0x80127F24 };
            }
            0x80127F24 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80127F30 } else { 0x80127F2C };
            }
            0x80127F2C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80127F2C); return;
            }
            0x80127F30 => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80127F94 } else { 0x80127F40 };
            }
            0x80127F40 => {
                cyc += 4;
                p.r[5] = 0x00000052;
                p.r[6] = 0x00000052;
                p.r[31] = 0x80127F50;
                p.r[7] = 0x00000030;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x80127F50 => {
                cyc += 2;
                p.r[31] = 0x80127F58;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80127F58 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80127F80 } else { 0x80127F64 };
            }
            0x80127F64 => {
                cyc += 2;
                p.r[31] = 0x80127F6C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x80127F6C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127F78;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x80127F78 => {
                cyc += 2;
                cur_pc = 0x80127F94;
            }
            0x80127F80 => {
                cyc += 2;
                p.r[31] = 0x80127F88;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x80127F88 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127F94;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x80127F94 => {
                cyc += 9;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000E04)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                if b_taken { p.cycles = cyc; p.pc = 0x80128058; return; }
                cur_pc = 0x80127FB8;
            }
            0x80127FB8 => {
                cyc += 5;
                p.r[4] = 0x00000005;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80127FCC;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x80127FCC => {
                cyc += 4;
                p.r[16] = p.r[17].wrapping_add(p.r[21]);
                p.r[4] = p.r[16];
                p.r[31] = 0x80127FDC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80127FDC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80127FE8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011223C; return;
            }
            0x80127FE8 => {
                cyc += 15;
                p.r[5] = p.r[16];
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000E08));
                p.r[6] = p.r[21].wrapping_add(0x0000000C);
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[17].wrapping_add(p.r[23]);
                p.r[2] = 0x00000028;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80128024;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

