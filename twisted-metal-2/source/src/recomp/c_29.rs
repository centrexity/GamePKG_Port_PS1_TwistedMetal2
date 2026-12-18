// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80106DEC {
        if v_pc < 0x801067B8 {
            if v_pc >= 0x8010602C && v_pc <= 0x80106248 { f_8010602c(p); return; }
            if v_pc >= 0x80106264 && v_pc <= 0x801063C0 { f_80106264(p); return; }
            if v_pc >= 0x801063C8 && v_pc <= 0x80106570 { f_801063c8(p); return; }
            if v_pc >= 0x80106590 && v_pc <= 0x801067B0 { f_80106590(p); return; }
        } else {
            if v_pc >= 0x801067B8 && v_pc <= 0x801068B8 { f_801067b8(p); return; }
            if v_pc >= 0x801068C4 && v_pc <= 0x80106A5C { f_801068c4(p); return; }
            if v_pc >= 0x80106A68 && v_pc <= 0x80106B7C { f_80106a68(p); return; }
            if v_pc >= 0x80106B9C && v_pc <= 0x80106CDC { f_80106b9c(p); return; }
            if v_pc >= 0x80106CE8 && v_pc <= 0x80106DDC { f_80106ce8(p); return; }
        }
    } else {
        if v_pc < 0x801077F4 {
            if v_pc >= 0x80106DEC && v_pc <= 0x80107034 { f_80106dec(p); return; }
            if v_pc >= 0x8010703C && v_pc <= 0x80107340 { f_8010703c(p); return; }
            if v_pc >= 0x80107348 && v_pc <= 0x80107518 { f_80107348(p); return; }
            if v_pc >= 0x80107540 && v_pc <= 0x801076C4 { f_80107540(p); return; }
            if v_pc >= 0x801076D0 && v_pc <= 0x801077E4 { f_801076d0(p); return; }
        } else {
            if v_pc >= 0x801077F4 && v_pc <= 0x8010791C { f_801077f4(p); return; }
            if v_pc >= 0x80107920 && v_pc <= 0x80107B28 { f_80107920(p); return; }
            if v_pc >= 0x80107B3C && v_pc <= 0x80107C84 { f_80107b3c(p); return; }
            if v_pc >= 0x80107CBC && v_pc <= 0x80107E50 { f_80107cbc(p); return; }
            if v_pc >= 0x80107E5C && v_pc <= 0x80107FD8 { f_80107e5c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8010602c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010602C => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x8010604C } else { 0x80106038 };
            }
            0x80106038 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                cur_pc = 0x8010604C;
            }
            0x8010604C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80106080;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80106080 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19];
                p.r[6] = p.r[16];
                p.r[31] = 0x801060E0;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x801060E0 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80106104 } else { 0x801060EC };
            }
            0x801060EC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                cur_pc = 0x80106104;
            }
            0x80106104 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80106138;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80106138 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19];
                p.r[6] = p.r[16];
                p.r[31] = 0x80106198;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x80106198 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x801061A4;
            }
            0x801061A4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000029;
                cur_pc = if b_taken { 0x801061B8 } else { 0x801061AC };
            }
            0x801061AC => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x801061B8 => {
                cyc += 2;
                p.r[31] = 0x801061C0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801061C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x801061D8 } else { 0x801061C8 };
            }
            0x801061C8 => {
                cyc += 2;
                p.r[31] = 0x801061D0;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801061D0 => {
                cyc += 2;
                cur_pc = 0x801061E0;
            }
            0x801061D8 => {
                cyc += 2;
                p.r[31] = 0x801061E0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801061E0 => {
                cyc += 2;
                p.r[31] = 0x801061E8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801061E8 => {
                cyc += 2;
                p.r[31] = 0x801061F0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801061F0 => {
                cyc += 2;
                p.r[4] = 0x00000029;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x801061F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                cur_pc = if b_taken { 0x8010623C } else { 0x80106208 };
            }
            0x80106208 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x8010621C;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x8010621C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.cycles = cyc; p.pc = 0x80106264; return;
            }
            0x8010623C => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80106248;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80106248 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.cycles = cyc; p.pc = 0x80106264; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106264(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106264 => {
                cyc += 14;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = 0x000000A0;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010629C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010629C => {
                cyc += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x00000028;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x801062F8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D9A08; return;
            }
            0x801062F8 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106304;
            }
            0x80106304 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000002B;
                cur_pc = if b_taken { 0x80106318 } else { 0x8010630C };
            }
            0x8010630C => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80106318 => {
                cyc += 2;
                p.r[31] = 0x80106320;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80106320 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80106338 } else { 0x80106328 };
            }
            0x80106328 => {
                cyc += 2;
                p.r[31] = 0x80106330;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80106330 => {
                cyc += 2;
                cur_pc = 0x80106340;
            }
            0x80106338 => {
                cyc += 2;
                p.r[31] = 0x80106340;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80106340 => {
                cyc += 2;
                p.r[31] = 0x80106348;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80106348 => {
                cyc += 2;
                p.r[31] = 0x80106350;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80106350 => {
                cyc += 2;
                p.r[4] = 0x0000002B;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x80106358 => {
                cyc += 6;
                p.r[4] = p.r[22];
                p.r[16] = p.r[30] & 0xFF;
                p.r[5] = p.r[16];
                p.r[6] = 0x00000007;
                p.r[31] = 0x80106370;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80106370 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x8010637C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8010EF44; return;
            }
            0x8010637C => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0x0000002D;
                cur_pc = if b_taken { 0x80106390 } else { 0x80106384 };
            }
            0x80106384 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80106390 => {
                cyc += 2;
                p.r[31] = 0x80106398;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80106398 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x801063B0 } else { 0x801063A0 };
            }
            0x801063A0 => {
                cyc += 2;
                p.r[31] = 0x801063A8;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801063A8 => {
                cyc += 2;
                cur_pc = 0x801063B8;
            }
            0x801063B0 => {
                cyc += 2;
                p.r[31] = 0x801063B8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801063B8 => {
                cyc += 2;
                p.r[31] = 0x801063C0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801063C0 => {
                cyc += 2;
                p.r[31] = 0x801063C8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801063c8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801063C8 => {
                cyc += 2;
                p.r[4] = 0x0000002D;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x801063D0 => {
                cyc += 3;
                p.r[5] = p.r[30] & 0xFF;
                p.r[31] = 0x801063DC;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x8010A5F0; return;
            }
            0x801063DC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x801063E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                cur_pc = if b_taken { 0x80106428 } else { 0x801063F4 };
            }
            0x801063F4 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80106408;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80106408 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80106450;
            }
            0x80106428 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80106434;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80106434 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x80106450;
            }
            0x80106450 => {
                cyc += 16;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80106490;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80106490 => {
                cyc += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x0000000C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x801064EC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D9E60; return;
            }
            0x801064EC => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x801064F8;
            }
            0x801064F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000031;
                cur_pc = if b_taken { 0x8010650C } else { 0x80106500 };
            }
            0x80106500 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x8010650C => {
                cyc += 2;
                p.r[31] = 0x80106514;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80106514 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8010652C } else { 0x8010651C };
            }
            0x8010651C => {
                cyc += 2;
                p.r[31] = 0x80106524;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80106524 => {
                cyc += 2;
                cur_pc = 0x80106534;
            }
            0x8010652C => {
                cyc += 2;
                p.r[31] = 0x80106534;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80106534 => {
                cyc += 2;
                p.r[31] = 0x8010653C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8010653C => {
                cyc += 2;
                p.r[31] = 0x80106544;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80106544 => {
                cyc += 2;
                p.r[4] = 0x00000031;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x8010654C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                if b_taken { p.cycles = cyc; p.pc = 0x80106590; return; }
                cur_pc = 0x8010655C;
            }
            0x8010655C => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80106570;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80106570 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.cycles = cyc; p.pc = 0x801065B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106590(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106590 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x8010659C;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x8010659C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x801065B8;
            }
            0x801065B8 => {
                cyc += 16;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801065F8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801065F8 => {
                cyc += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x8010665C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D98E0; return;
            }
            0x8010665C => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x8010666C;
            }
            0x8010666C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000033;
                cur_pc = if b_taken { 0x80106680 } else { 0x80106674 };
            }
            0x80106674 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x801066C4;
            }
            0x80106680 => {
                cyc += 2;
                p.r[31] = 0x80106688;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80106688 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x801066A0 } else { 0x80106690 };
            }
            0x80106690 => {
                cyc += 2;
                p.r[31] = 0x80106698;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80106698 => {
                cyc += 2;
                cur_pc = 0x801066A8;
            }
            0x801066A0 => {
                cyc += 2;
                p.r[31] = 0x801066A8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801066A8 => {
                cyc += 2;
                p.r[31] = 0x801066B0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801066B0 => {
                cyc += 2;
                p.r[31] = 0x801066B8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801066B8 => {
                cyc += 3;
                p.r[4] = 0x00000033;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x801066C4;
            }
            0x801066C4 => {
                cyc += 5;
                p.r[7] = 0x00000063;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x801066D8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D33FC; return;
            }
            0x801066D8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x801066E0 => {
                cyc += 6;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80184DC0;
                p.r[2] = (p.ram[0x61370] as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8010684C; return; }
                cur_pc = 0x801066F8;
            }
            0x801066F8 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[3] = 0x00000001;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80106728 } else { 0x8010671C };
            }
            0x8010671C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                cur_pc = 0x80106728;
            }
            0x80106728 => {
                cyc += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = 0x00000053;
                p.w16(p.r[7], p.r[2] as u16);
                p.r[5] = p.r[8].wrapping_add(0x000000A8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[1] = 0x80180000;
                p.w32_ram(0x61373, p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[6] = 0x0000000C;
                p.r[2] = 0x00000002;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61371, 0, p.r[2] as u16);
                p.r[2] = p.r[23].wrapping_add(0x000000A4);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61372, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61374, p.r[8]);
                p.r[31] = 0x80106778;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80106778 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61374];
                p.r[6] = 0x0000000C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80106794;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80106794 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61374];
                p.r[6] = 0x00000008;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x801067B0;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x801067B0 => {
                cyc += 2;
                p.r[31] = 0x801067B8;
                p.r[4] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801067b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801067B8 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000035;
                cur_pc = if b_taken { 0x801067D0 } else { 0x801067C4 };
            }
            0x801067C4 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x80106814;
            }
            0x801067D0 => {
                cyc += 2;
                p.r[31] = 0x801067D8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801067D8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x801067F0 } else { 0x801067E0 };
            }
            0x801067E0 => {
                cyc += 2;
                p.r[31] = 0x801067E8;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801067E8 => {
                cyc += 2;
                cur_pc = 0x801067F8;
            }
            0x801067F0 => {
                cyc += 2;
                p.r[31] = 0x801067F8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801067F8 => {
                cyc += 2;
                p.r[31] = 0x80106800;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80106800 => {
                cyc += 2;
                p.r[31] = 0x80106808;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80106808 => {
                cyc += 1;
                p.r[4] = 0x00000035;
                cur_pc = 0x8010680C;
            }
            0x8010680C => {
                cyc += 2;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80106814;
            }
            0x80106814 => {
                cyc += 2;
                p.r[31] = 0x8010681C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8010681C => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106828;
            }
            0x80106828 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106840;
            }
            0x80106840 => {
                cyc += 3;
                p.w8(p.r[22].wrapping_add(0x00000458), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x8010684C => {
                cyc += 8;
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x8010686C => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[31] = 0x80106878;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80106878 => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.r[31] = 0x80106884;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x80106884 => {
                cyc += 2;
                p.r[21] = 0x00000000;
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000088));
                cur_pc = 0x8010688C;
            }
            0x8010688C => {
                cyc += 2;
                p.r[31] = 0x80106894;
                p.cycles = cyc; p.pc = 0x8011CED0; return;
            }
            0x80106894 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801069F0; return; }
                cur_pc = 0x801068A0;
            }
            0x801068A0 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                let b_taken = p.r[8] == p.r[21];
                p.r[4] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x801069E8; return; }
                cur_pc = 0x801068B0;
            }
            0x801068B0 => {
                cyc += 2;
                p.r[31] = 0x801068B8;
                p.r[5] = p.r[29].wrapping_add(0x0000005C);
                p.cycles = cyc; p.pc = 0x8011CFD0; return;
            }
            0x801068B8 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801069E8 } else { 0x801068C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801068c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801068C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000005C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106900 } else { 0x801068D4 };
            }
            0x801068D4 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[16].wrapping_add(0x000006FC);
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[20] = p.r[16].wrapping_add(0x0000009C);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801068F8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x801068F8 => {
                cyc += 2;
                p.r[22] = p.r[2];
                cur_pc = 0x80106928;
            }
            0x80106900 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[16].wrapping_add(0x0000073C);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r[16].wrapping_add(0x0000006C);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80106924;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80106924 => {
                cyc += 1;
                p.r[22] = p.r[2];
                cur_pc = 0x80106928;
            }
            0x80106928 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[31] = 0x80106934;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011EBE0; return;
            }
            0x80106934 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801069E8 } else { 0x80106940 };
            }
            0x80106940 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801069E8 } else { 0x80106950 };
            }
            0x80106950 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010696C } else { 0x80106968 };
            }
            0x80106968 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010696C;
            }
            0x8010696C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x801069E8 } else { 0x80106978 };
            }
            0x80106978 => {
                cyc += 2;
                p.r[31] = 0x80106980;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x80106980 => {
                cyc += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x0000005C)) as u32;
                p.r[4] = p.r[16];
                p.r[6] = 0x00000007;
                p.r[31] = 0x80106994;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80106994 => {
                cyc += 21;
                p.r[2] = p.r32(p.r[19]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000118));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801069E8;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x801069E8 => {
                cyc += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010688C; return;
            }
            0x801069F0 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80106BB0; return; }
                cur_pc = 0x801069FC;
            }
            0x801069FC => {
                cyc += 2;
                p.r[31] = 0x80106A04;
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            0x80106A04 => {
                cyc += 2;
                p.r[17] = p.r[2];
                p.r[16] = p.r[2];
                cur_pc = 0x80106A0C;
            }
            0x80106A0C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80106B9C; return; }
                cur_pc = 0x80106A20;
            }
            0x80106A20 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80106A4C } else { 0x80106A48 };
            }
            0x80106A48 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80106A4C;
            }
            0x80106A4C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106A5C } else { 0x80106A58 };
            }
            0x80106A58 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106A5C;
            }
            0x80106A5C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80106A6C } else { 0x80106A68 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106a68(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106A68 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80106A6C;
            }
            0x80106A6C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106AA8 } else { 0x80106A78 };
            }
            0x80106A78 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106A94 } else { 0x80106A90 };
            }
            0x80106A90 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106A94;
            }
            0x80106A94 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106B50 } else { 0x80106AA0 };
            }
            0x80106AA0 => {
                cyc += 2;
                cur_pc = 0x80106AD0;
            }
            0x80106AA8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106AC4 } else { 0x80106AC0 };
            }
            0x80106AC0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106AC4;
            }
            0x80106AC4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106B50 } else { 0x80106AD0 };
            }
            0x80106AD0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106AF0 } else { 0x80106AEC };
            }
            0x80106AEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106AF0;
            }
            0x80106AF0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80106B00 } else { 0x80106AFC };
            }
            0x80106AFC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80106B00;
            }
            0x80106B00 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106B1C } else { 0x80106B0C };
            }
            0x80106B0C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80106B2C;
            }
            0x80106B1C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80106B2C;
            }
            0x80106B2C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106B38 } else { 0x80106B34 };
            }
            0x80106B34 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106B38;
            }
            0x80106B38 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80106B7C } else { 0x80106B48 };
            }
            0x80106B48 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80106BA0; return;
            }
            0x80106B50 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106B6C } else { 0x80106B68 };
            }
            0x80106B68 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106B6C;
            }
            0x80106B6C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80106B9C; return; }
                cur_pc = 0x80106B7C;
            }
            0x80106B7C => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x0000000F;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80106B9C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106b9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106B9C => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x80106BA0;
            }
            0x80106BA0 => {
                cyc += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80106A0C; return; }
                cur_pc = 0x80106BB0;
            }
            0x80106BB0 => {
                cyc += 2;
                p.r[31] = 0x80106BB8;
                p.r[21] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x80106BB8 => {
                cyc += 1;
                p.r[16] = p.r[2];
                cur_pc = 0x80106BBC;
            }
            0x80106BBC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80106D64; return; }
                cur_pc = 0x80106BD4;
            }
            0x80106BD4 => {
                cyc += 19;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0FC;
                p.r[2] = p.ram[0x33C3F];
                p.r[3] = p.ram[0x33C40];
                p.r[4] = p.ram[0x33C41];
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80106C24 } else { 0x80106C20 };
            }
            0x80106C20 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80106C24;
            }
            0x80106C24 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106C34 } else { 0x80106C30 };
            }
            0x80106C30 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106C34;
            }
            0x80106C34 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80106C44 } else { 0x80106C40 };
            }
            0x80106C40 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80106C44;
            }
            0x80106C44 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106C80 } else { 0x80106C50 };
            }
            0x80106C50 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106C6C } else { 0x80106C68 };
            }
            0x80106C68 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106C6C;
            }
            0x80106C6C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80106D2C; return; }
                cur_pc = 0x80106C78;
            }
            0x80106C78 => {
                cyc += 2;
                cur_pc = 0x80106CA8;
            }
            0x80106C80 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106C9C } else { 0x80106C98 };
            }
            0x80106C98 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106C9C;
            }
            0x80106C9C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80106D2C; return; }
                cur_pc = 0x80106CA8;
            }
            0x80106CA8 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106CCC } else { 0x80106CC8 };
            }
            0x80106CC8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106CCC;
            }
            0x80106CCC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80106CDC } else { 0x80106CD8 };
            }
            0x80106CD8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80106CDC;
            }
            0x80106CDC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80106CF8 } else { 0x80106CE8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106ce8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106CE8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80106D08;
            }
            0x80106CF8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80106D08;
            }
            0x80106D08 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80106D14 } else { 0x80106D10 };
            }
            0x80106D10 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80106D14;
            }
            0x80106D14 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x80106D5C } else { 0x80106D24 };
            }
            0x80106D24 => {
                cyc += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                cur_pc = 0x80106D68;
            }
            0x80106D2C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80106D4C } else { 0x80106D48 };
            }
            0x80106D48 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80106D4C;
            }
            0x80106D4C => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x80106D64 } else { 0x80106D5C };
            }
            0x80106D5C => {
                cyc += 2;
                p.r[31] = 0x80106D64;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x80106D64 => {
                cyc += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                cur_pc = 0x80106D68;
            }
            0x80106D68 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x80106BBC; return; }
                cur_pc = 0x80106D74;
            }
            0x80106D74 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000037;
                cur_pc = if b_taken { 0x80106D8C } else { 0x80106D80 };
            }
            0x80106D80 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80106D8C => {
                cyc += 2;
                p.r[31] = 0x80106D94;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80106D94 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80106DAC } else { 0x80106D9C };
            }
            0x80106D9C => {
                cyc += 2;
                p.r[31] = 0x80106DA4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80106DA4 => {
                cyc += 2;
                cur_pc = 0x80106DB4;
            }
            0x80106DAC => {
                cyc += 2;
                p.r[31] = 0x80106DB4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80106DB4 => {
                cyc += 2;
                p.r[31] = 0x80106DBC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80106DBC => {
                cyc += 2;
                p.r[31] = 0x80106DC4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80106DC4 => {
                cyc += 2;
                p.r[4] = 0x00000037;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x80106DCC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106DDC;
            }
            0x80106DDC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80107374 } else { 0x80106DEC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106dec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80106DEC => {
                cyc += 2;
                p.r[31] = 0x80106DF4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8010EEA8; return;
            }
            0x80106DF4 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x0000000B), 0u32 as u8);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                p.r[3] = 0x00000001;
                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106E18;
            }
            0x80106E18 => {
                cyc += 3;
                p.w8(p.r[22].wrapping_add(0x00000458), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80106E24 => {
                cyc += 6;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184E70;
                p.r[2] = p.ram[0x6139C];
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80106E3C;
            }
            0x80106E3C => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x61385] as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61384, 0, p.r[30] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[30] & 0xFF;
                cur_pc = if b_taken { 0x80106EB4 } else { 0x80106E54 };
            }
            0x80106E54 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000915;
                cur_pc = if b_taken { 0x80106EB4 } else { 0x80106E5C };
            }
            0x80106E5C => {
                cyc += 7;
                p.r[5] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 16, 0u32 as u16);
                p.r[31] = 0x80106E78;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80106E78 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = 0x00000000;
                p.r[31] = 0x80106E98;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x80106E98 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[6] = 0x00000000;
                p.r[31] = 0x80106EAC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010B5C4; return;
            }
            0x80106EAC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80106EB4 => {
                cyc += 15;
                p.r[4] = 0x00000915;
                p.r[5] = 0x00000000;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[16] = 0x00000001;
                p.r[2] = 0x00000064;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 0, p.r[16] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6139B, p.r[19]);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61384, 16, p.r[8] as u16);
                p.r[31] = 0x80106EF0;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80106EF0 => {
                cyc += 18;
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[16] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80106F64 } else { 0x80106F38 };
            }
            0x80106F38 => {
                cyc += 11;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80106F80;
            }
            0x80106F64 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x80106F80;
            }
            0x80106F80 => {
                cyc += 24;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000004C));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[17] = p.r[18].wrapping_add(0x00000020);
                p.r[5] = p.r[17];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80106FE0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80106FE0 => {
                cyc += 6;
                p.r[2] = 0x00000042;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61387, p.r[2]);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000003B;
                cur_pc = if b_taken { 0x80107004 } else { 0x80106FF8 };
            }
            0x80106FF8 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80107004 => {
                cyc += 2;
                p.r[31] = 0x8010700C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8010700C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80107024 } else { 0x80107014 };
            }
            0x80107014 => {
                cyc += 2;
                p.r[31] = 0x8010701C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8010701C => {
                cyc += 2;
                cur_pc = 0x8010702C;
            }
            0x80107024 => {
                cyc += 2;
                p.r[31] = 0x8010702C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8010702C => {
                cyc += 2;
                p.r[31] = 0x80107034;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80107034 => {
                cyc += 2;
                p.r[31] = 0x8010703C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010703c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010703C => {
                cyc += 2;
                p.r[4] = 0x0000003B;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x80107044 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                cur_pc = if b_taken { 0x80107088 } else { 0x80107054 };
            }
            0x80107054 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80107068;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80107068 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x801070B0;
            }
            0x80107088 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80107094;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80107094 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x801070B0;
            }
            0x801070B0 => {
                cyc += 18;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[20];
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801070F8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801070F8 => {
                cyc += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[21] = 0x0000000A;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[8] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B28;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[16];
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80107164;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x80107164 => {
                cyc += 18;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x801071AC;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801071AC => {
                cyc += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19];
                p.r[6] = p.r[16];
                p.r[31] = 0x8010720C;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x8010720C => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80107230 } else { 0x80107218 };
            }
            0x80107218 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                cur_pc = 0x80107230;
            }
            0x80107230 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80107264;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80107264 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19];
                p.r[6] = p.r[16];
                p.r[31] = 0x801072C4;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x801072C4 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x801072E0 } else { 0x801072D0 };
            }
            0x801072D0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x801072E0;
            }
            0x801072E0 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = 0x00000007;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[6] = p.r[16];
                p.r[31] = 0x80107300;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D9AE0; return;
            }
            0x80107300 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000D;
                cur_pc = if b_taken { 0x80107318 } else { 0x8010730C };
            }
            0x8010730C => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80107318 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80107328;
            }
            0x80107328 => {
                cyc += 2;
                p.r[31] = 0x80107330;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80107330 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x80107348; return; }
                cur_pc = 0x80107338;
            }
            0x80107338 => {
                cyc += 2;
                p.r[31] = 0x80107340;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80107340 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107350; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107348(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107348 => {
                cyc += 2;
                p.r[31] = 0x80107350;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80107350 => {
                cyc += 2;
                p.r[31] = 0x80107358;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80107358 => {
                cyc += 2;
                p.r[31] = 0x80107360;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80107360 => {
                cyc += 1;
                p.r[4] = 0x0000000D;
                cur_pc = 0x80107364;
            }
            0x80107364 => {
                cyc += 2;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x8010736C;
            }
            0x8010736C => {
                cyc += 2;
                p.r[31] = 0x80107374;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80107374 => {
                cyc += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[2] = 0x00000001;
                p.w8(p.r[8].wrapping_add(0x00000009), p.r[2] as u8);
                cur_pc = 0x80107380;
            }
            0x80107380 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x000000B8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801073B4 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801073E4 } else { 0x801073D0 };
            }
            0x801073D0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801073E8 } else { 0x801073E4 };
            }
            0x801073E4 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                cur_pc = 0x801073E8;
            }
            0x801073E8 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[7] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[5] != p.r[2];
                cur_pc = if b_taken { 0x801074E4 } else { 0x80107404 };
            }
            0x80107404 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80107430 } else { 0x8010742C };
            }
            0x8010742C => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                cur_pc = 0x80107430;
            }
            0x80107430 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = p.r[6].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x80107540; return; }
                cur_pc = 0x80107458;
            }
            0x80107458 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x80107540; return; }
                cur_pc = 0x80107470;
            }
            0x80107470 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010749C } else { 0x80107498 };
            }
            0x80107498 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[3] as u8);
                cur_pc = 0x8010749C;
            }
            0x8010749C => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80107540; return; }
                cur_pc = 0x801074C4;
            }
            0x801074C4 => {
                cyc += 2;
                cur_pc = 0x80107458;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801074CC => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x80107540; return; }
                cur_pc = 0x801074E4;
            }
            0x801074E4 => {
                cyc += 12;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80107518 } else { 0x80107514 };
            }
            0x80107514 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                cur_pc = 0x80107518;
            }
            0x80107518 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if !b_taken { p.cycles = cyc; p.pc = 0x80107540; return; }
                cur_pc = 0x801074CC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107540(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107540 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x8010756C } else { 0x80107568 };
            }
            0x80107568 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[6] as u8);
                cur_pc = 0x8010756C;
            }
            0x8010756C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80107574 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                p.r[3] = 0x00000000;
                cur_pc = 0x8010757C;
            }
            0x8010757C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x801075C0 } else { 0x80107594 };
            }
            0x80107594 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B4)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == p.r[4];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801075C0 } else { 0x801075AC };
            }
            0x801075AC => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x8010757C } else { 0x801075BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801075BC => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801075C0;
            }
            0x801075C0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801075C8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                cur_pc = if b_taken { 0x80107624 } else { 0x80107608 };
            }
            0x80107608 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[30]) as u32;
                p.r[16] = p.r[30].wrapping_add(0x000006DC);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010761C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010761C => {
                cyc += 2;
                cur_pc = 0x80107638;
            }
            0x80107624 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[30].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[30].wrapping_add(0x0000071C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107638;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80107638 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80107644;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x80107644 => {
                cyc += 3;
                p.r[21] = p.r[2];
                let b_taken = (p.r[21] as i32) < 0;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80107ACC; return; }
                cur_pc = 0x80107650;
            }
            0x80107650 => {
                cyc += 2;
                p.r[31] = 0x80107658;
                p.r[23] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80107658 => {
                cyc += 2;
                p.r[31] = 0x80107660;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x80107660 => {
                cyc += 7;
                p.r[19] = 0x00000050;
                p.r[17] = 0x00000000;
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[18] = p.r32(p.r[18].wrapping_add(0x00000118));
                let b_taken = (p.r[22] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010780C; return; }
                cur_pc = 0x8010767C;
            }
            0x8010767C => {
                cyc += 2;
                p.r[31] = 0x80107684;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80107684 => {
                cyc += 11;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x801076B4 } else { 0x801076B0 };
            }
            0x801076B0 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x801076B4;
            }
            0x801076B4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801076C4 } else { 0x801076C0 };
            }
            0x801076C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801076C4;
            }
            0x801076C4 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x801076D4 } else { 0x801076D0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801076d0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801076D0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x801076D4;
            }
            0x801076D4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80107710 } else { 0x801076E0 };
            }
            0x801076E0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801076FC } else { 0x801076F8 };
            }
            0x801076F8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801076FC;
            }
            0x801076FC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80107794 } else { 0x80107708 };
            }
            0x80107708 => {
                cyc += 2;
                cur_pc = 0x80107738;
            }
            0x80107710 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010772C } else { 0x80107728 };
            }
            0x80107728 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010772C;
            }
            0x8010772C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80107794 } else { 0x80107738 };
            }
            0x80107738 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107758 } else { 0x80107754 };
            }
            0x80107754 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107758;
            }
            0x80107758 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80107768 } else { 0x80107764 };
            }
            0x80107764 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80107768;
            }
            0x80107768 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80107784 } else { 0x80107774 };
            }
            0x80107774 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x801077A4;
            }
            0x80107784 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x801077A4;
            }
            0x80107794 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x801077A4;
            }
            0x801077A4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801077B0 } else { 0x801077AC };
            }
            0x801077AC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801077B0;
            }
            0x801077B0 => {
                cyc += 5;
                p.r[3] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[18];
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801077FC; return; }
                cur_pc = 0x801077C4;
            }
            0x801077C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801077FC; return; }
                cur_pc = 0x801077CC;
            }
            0x801077CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801077FC; return; }
                cur_pc = 0x801077D4;
            }
            0x801077D4 => {
                cyc += 4;
                p.r[19] = p.r[3];
                p.r[23] = p.r32(p.r[7].wrapping_add(0x00000118));
                p.r[31] = 0x801077E4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x801077E4 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.r[4] = p.r[17];
                p.r[31] = 0x801077F4;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801077f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801077F4 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x0000053C), p.r[2]);
                cur_pc = 0x801077FC;
            }
            0x801077FC => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010767C; return; }
                cur_pc = 0x8010780C;
            }
            0x8010780C => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[8] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801079C8; return; }
                cur_pc = 0x8010781C;
            }
            0x8010781C => {
                cyc += 2;
                p.r[31] = 0x80107824;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80107824 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801079B4; return; }
                cur_pc = 0x80107834;
            }
            0x80107834 => {
                cyc += 2;
                p.r[31] = 0x8010783C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010783C => {
                cyc += 11;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010786C } else { 0x80107868 };
            }
            0x80107868 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010786C;
            }
            0x8010786C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010787C } else { 0x80107878 };
            }
            0x80107878 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010787C;
            }
            0x8010787C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010788C } else { 0x80107888 };
            }
            0x80107888 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010788C;
            }
            0x8010788C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801078C8 } else { 0x80107898 };
            }
            0x80107898 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801078B4 } else { 0x801078B0 };
            }
            0x801078B0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801078B4;
            }
            0x801078B4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010794C; return; }
                cur_pc = 0x801078C0;
            }
            0x801078C0 => {
                cyc += 2;
                cur_pc = 0x801078F0;
            }
            0x801078C8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801078E4 } else { 0x801078E0 };
            }
            0x801078E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801078E4;
            }
            0x801078E4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010794C; return; }
                cur_pc = 0x801078F0;
            }
            0x801078F0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107910 } else { 0x8010790C };
            }
            0x8010790C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107910;
            }
            0x80107910 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80107920; return; }
                cur_pc = 0x8010791C;
            }
            0x8010791C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80107920; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107920(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107920 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010793C } else { 0x8010792C };
            }
            0x8010792C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010795C;
            }
            0x8010793C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010795C;
            }
            0x8010794C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010795C;
            }
            0x8010795C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107968 } else { 0x80107964 };
            }
            0x80107964 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107968;
            }
            0x80107968 => {
                cyc += 5;
                p.r[3] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[18];
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                cur_pc = if b_taken { 0x801079B4 } else { 0x8010797C };
            }
            0x8010797C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x801079B4 } else { 0x80107984 };
            }
            0x80107984 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801079B4 } else { 0x8010798C };
            }
            0x8010798C => {
                cyc += 4;
                p.r[19] = p.r[3];
                p.r[23] = p.r32(p.r[7].wrapping_add(0x00000118));
                p.r[31] = 0x8010799C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010799C => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.r[4] = p.r[17];
                p.r[31] = 0x801079AC;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x801079AC => {
                cyc += 2;
                p.r[20] = 0x00000000;
                p.w32(p.r[28].wrapping_add(0x0000053C), p.r[2]);
                cur_pc = 0x801079B4;
            }
            0x801079B4 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010781C; return; }
                cur_pc = 0x801079C8;
            }
            0x801079C8 => {
                cyc += 9;
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[23] as i32) >= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80107A24 } else { 0x801079EC };
            }
            0x801079EC => {
                cyc += 14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B6), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[2] = 0x00000001;
                cur_pc = 0x80107AA4;
            }
            0x80107A24 => {
                cyc += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B4), p.r[8] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[8] == 0u32;
                cur_pc = if b_taken { 0x80107A54 } else { 0x80107A44 };
            }
            0x80107A44 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000053C));
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[20];
                cur_pc = 0x80107A60;
            }
            0x80107A54 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000053C));
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[20];
                cur_pc = 0x80107A60;
            }
            0x80107A60 => {
                cyc += 6;
                p.r[6] = 0x00000006;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B6), p.r[2] as u16);
                p.r[31] = 0x80107A78;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80107A78 => {
                cyc += 11;
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[23] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[8]);
                p.r[2] = 0x00000001;
                cur_pc = 0x80107AA4;
            }
            0x80107AA4 => {
                cyc += 10;
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BA), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[4]);
                cur_pc = 0x80107ACC;
            }
            0x80107ACC => {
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
            0x80107B00 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x80107B44; return; }
                cur_pc = 0x80107B28;
            }
            0x80107B28 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[4]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107B3C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107b3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107B3C => {
                cyc += 2;
                cur_pc = 0x80107B58;
            }
            0x80107B44 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107B58;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80107B58 => {
                cyc += 2;
                p.r[31] = 0x80107B60;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80107B60 => {
                cyc += 2;
                p.r[31] = 0x80107B68;
                p.r[21] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x80107B68 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[31] = 0x80107B74;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80107B74 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if p.r[3] < 0x00000003 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80107BB0 } else { 0x80107B84 };
            }
            0x80107B84 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80107B9C } else { 0x80107B8C };
            }
            0x80107B8C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80107E94; return; }
                cur_pc = 0x80107B94;
            }
            0x80107B94 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80108490; return;
            }
            0x80107B9C => {
                cyc += 3;
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80107E94; return; }
                cur_pc = 0x80107BA8;
            }
            0x80107BA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80108490; return;
            }
            0x80107BB0 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80107CDC; return; }
                cur_pc = 0x80107BB8;
            }
            0x80107BB8 => {
                cyc += 2;
                p.r[31] = 0x80107BC0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80107BC0 => {
                cyc += 4;
                p.r[18] = p.r[2];
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107BD0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80107BD0 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[31] = 0x80107BEC;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x80107BEC => {
                cyc += 1;
                p.r[20] = p.r[2];
                cur_pc = 0x80107BF0;
            }
            0x80107BF0 => {
                cyc += 2;
                p.r[31] = 0x80107BF8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D44E0; return;
            }
            0x80107BF8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80107CBC; return; }
                cur_pc = 0x80107C10;
            }
            0x80107C10 => {
                cyc += 2;
                p.r[31] = 0x80107C18;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x80107C18 => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80107CBC; return; }
                cur_pc = 0x80107C24;
            }
            0x80107C24 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80107C64 } else { 0x80107C44 };
            }
            0x80107C44 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80107C84;
            }
            0x80107C64 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80107C84;
            }
            0x80107C84 => {
                cyc += 14;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162938;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80107CBC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80112600; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107cbc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107CBC => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107BF0; return; }
                cur_pc = 0x80107CCC;
            }
            0x80107CCC => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107BB8; return; }
                cur_pc = 0x80107CDC;
            }
            0x80107CDC => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x80107E48 } else { 0x80107CE4 };
            }
            0x80107CE4 => {
                cyc += 2;
                p.r[31] = 0x80107CEC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80107CEC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80107E38 } else { 0x80107CFC };
            }
            0x80107CFC => {
                cyc += 2;
                p.r[31] = 0x80107D04;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80107D04 => {
                cyc += 4;
                p.r[18] = p.r[2];
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107D14;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80107D14 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[31] = 0x80107D30;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x80107D30 => {
                cyc += 1;
                p.r[20] = p.r[2];
                cur_pc = 0x80107D34;
            }
            0x80107D34 => {
                cyc += 2;
                p.r[31] = 0x80107D3C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D44E0; return;
            }
            0x80107D3C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                cur_pc = if b_taken { 0x80107E28 } else { 0x80107D54 };
            }
            0x80107D54 => {
                cyc += 2;
                p.r[31] = 0x80107D5C;
                p.r[4] = p.r[17].wrapping_add(0x00000064);
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x80107D5C => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                cur_pc = if b_taken { 0x80107E28 } else { 0x80107D68 };
            }
            0x80107D68 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80107DA8 } else { 0x80107D88 };
            }
            0x80107D88 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80107DC8;
            }
            0x80107DA8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80107DC8;
            }
            0x80107DC8 => {
                cyc += 14;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162938;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80107E00;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80112600; return;
            }
            0x80107E00 => {
                cyc += 2;
                p.r[31] = 0x80107E08;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80107E08 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000006;
                p.r[31] = 0x80107E1C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80107E1C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80107E28;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x80107E28 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80107D34 } else { 0x80107E38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80107E38 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80107CE4 } else { 0x80107E48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80107E48 => {
                cyc += 2;
                p.r[31] = 0x80107E50;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x80107E50 => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8010848C } else { 0x80107E5C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107e5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80107E5C => {
                cyc += 14;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[3] = 0xFFFFFFFF;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[3] as u16);
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162938;
                p.cycles = cyc; p.pc = 0x80108464; return;
            }
            0x80107E94 => {
                cyc += 2;
                p.r[31] = 0x80107E9C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80107E9C => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = 0x0000015E;
                cur_pc = if b_taken { 0x80107ECC } else { 0x80107EA8 };
            }
            0x80107EA8 => {
                cyc += 9;
                p.r[16] = 0x000000FA;
                p.r[2] = 0xFFFFEE00;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC8, p.r[2]);
                p.r[2] = 0xFFFFF770;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC9, p.r[2]);
                p.r[2] = 0x00000320;
                cur_pc = 0x80107EE0;
            }
            0x80107ECC => {
                cyc += 5;
                p.r[2] = 0x00000A00;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC8, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC9, 0u32);
                cur_pc = 0x80107EE0;
            }
            0x80107EE0 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FCA, p.r[2]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80108178; return; }
                cur_pc = 0x80107EF0;
            }
            0x80107EF0 => {
                cyc += 2;
                p.r[20] = 0x80180000;
                p.r[20] = 0x80183F20;
                cur_pc = 0x80107EF8;
            }
            0x80107EF8 => {
                cyc += 2;
                p.r[31] = 0x80107F00;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80107F00 => {
                cyc += 4;
                p.r[18] = p.r[2];
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107F10;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80107F10 => {
                cyc += 14;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[20]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[2] = p.r[7].wrapping_add(0x000006FC);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FCA];
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80107F4C } else { 0x80107F48 };
            }
            0x80107F48 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80107F4C;
            }
            0x80107F4C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107F5C } else { 0x80107F58 };
            }
            0x80107F58 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107F5C;
            }
            0x80107F5C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80107F6C } else { 0x80107F68 };
            }
            0x80107F68 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80107F6C;
            }
            0x80107F6C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80107FAC } else { 0x80107F78 };
            }
            0x80107F78 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FCA];
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107F98 } else { 0x80107F94 };
            }
            0x80107F94 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107F98;
            }
            0x80107F98 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010806C; return; }
                cur_pc = 0x80107FA4;
            }
            0x80107FA4 => {
                cyc += 2;
                cur_pc = 0x80107FD8;
            }
            0x80107FAC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80107FCC } else { 0x80107FC8 };
            }
            0x80107FC8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80107FCC;
            }
            0x80107FCC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010806C; return; }
                cur_pc = 0x80107FD8;
            }
            0x80107FD8 => {
                cyc += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FCA];
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80108004 } else { 0x80108000 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

