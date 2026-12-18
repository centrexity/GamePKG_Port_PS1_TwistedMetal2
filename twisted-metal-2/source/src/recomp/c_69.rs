// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015705C {
        if v_pc >= 0x80156030 && v_pc <= 0x80156210 { f_80156030(p); return; }
        if v_pc >= 0x80156238 && v_pc <= 0x801564D8 { f_80156238(p); return; }
        if v_pc >= 0x80156504 && v_pc <= 0x801567B0 { f_80156504(p); return; }
        if v_pc >= 0x801567B8 && v_pc <= 0x80156974 { f_801567b8(p); return; }
        if v_pc >= 0x8015697C && v_pc <= 0x80156AF0 { f_8015697c(p); return; }
        if v_pc >= 0x80156B00 && v_pc <= 0x80156D80 { f_80156b00(p); return; }
        if v_pc >= 0x80156D8C && v_pc <= 0x80156EA8 { f_80156d8c(p); return; }
        if v_pc >= 0x80156EE8 && v_pc <= 0x8015704C { f_80156ee8(p); return; }
    } else {
        if v_pc >= 0x8015705C && v_pc <= 0x801571D8 { f_8015705c(p); return; }
        if v_pc >= 0x801571E0 && v_pc <= 0x801572F4 { f_801571e0(p); return; }
        if v_pc >= 0x80157300 && v_pc <= 0x801574A0 { f_80157300(p); return; }
        if v_pc >= 0x801574C0 && v_pc <= 0x801576DC { f_801574c0(p); return; }
        if v_pc >= 0x801576F4 && v_pc <= 0x80157960 { f_801576f4(p); return; }
        if v_pc >= 0x801579E0 && v_pc <= 0x80157BB4 { f_801579e0(p); return; }
        if v_pc >= 0x80157C04 && v_pc <= 0x80157EE8 { f_80157c04(p); return; }
        if v_pc >= 0x80157EF0 && v_pc <= 0x80157FF8 { f_80157ef0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80156030(p: &mut Psx) {
    match p.pc {
            0x80156030 => {
                p.cycles += 2;
                p.r[31] = 0x80156038;
                p.r[4] = p.r[17];
                p.pc = 0x801404A0; return;
            }
            0x80156038 => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80156044;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80149970; return;
            }
            0x80156044 => {
                p.cycles += 2;
                p.r[31] = 0x8015604C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410; return;
            }
            0x8015604C => {
                p.cycles += 2;
                p.r[31] = 0x80156054;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0; return;
            }
            0x80156054 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r[19].wrapping_add(0x00000020);
                p.r[5] = p.r[18];
                p.r[31] = 0x80156068;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80149970; return;
            }
            0x80156068 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[29].wrapping_add(0x000000A0);
                p.r[6] = p.r[29].wrapping_add(0x00000090);
                p.r[31] = 0x801560AC;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118; return;
            }
            0x801560AC => {
                p.cycles += 23;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000018), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[18];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[17] = p.r[19].wrapping_add(0x00000014);
                p.r[5] = p.r[17];
                p.r[6] = p.r[19].wrapping_add(0x00000034);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80156108;
                p.pc = 0x8015424C; return;
            }
            0x80156108 => {
                p.cycles += 9;
                p.r[4] = p.r[22] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[22]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A51A8;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[17];
                p.r[31] = 0x8015612C;
                p.r[6] = 0x00000003;
                p.pc = 0x801566C4; return;
            }
            0x8015612C => {
                p.cycles += 7;
                p.r[2] = p.r[22] << 5;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A51C0;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[5] = p.r[18];
                p.r[31] = 0x80156148;
                p.r[6] = 0x00000008;
                p.pc = 0x801566C4; return;
            }
            0x80156148 => {
                p.cycles += 15;
                p.r[4] = p.r[20];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000068), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000084), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000088), 0u32);
                p.r[31] = 0x80156184;
                p.w32(p.r[29].wrapping_add(0x0000008C), 0u32);
                p.pc = 0x80140984; return;
            }
            0x80156184 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[17];
                p.r[31] = 0x80156198;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80140984; return;
            }
            0x80156198 => {
                p.cycles += 2;
                p.r[31] = 0x801561A0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410; return;
            }
            0x801561A0 => {
                p.cycles += 2;
                p.r[31] = 0x801561A8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0; return;
            }
            0x801561A8 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000040);
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[31] = 0x801561B8;
                p.r[5] = p.r[18];
                p.pc = 0x80149970; return;
            }
            0x801561B8 => {
                p.cycles += 2;
                p.r[31] = 0x801561C0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410; return;
            }
            0x801561C0 => {
                p.cycles += 2;
                p.r[31] = 0x801561C8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0; return;
            }
            0x801561C8 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.r[16] = p.r[29].wrapping_add(0x00000070);
                p.r[31] = 0x801561D8;
                p.r[5] = p.r[16];
                p.pc = 0x80149970; return;
            }
            0x801561D8 => {
                p.cycles += 2;
                p.r[31] = 0x801561E0;
                p.r[4] = p.r[17];
                p.pc = 0x80140410; return;
            }
            0x801561E0 => {
                p.cycles += 2;
                p.r[31] = 0x801561E8;
                p.r[4] = p.r[17];
                p.pc = 0x801404A0; return;
            }
            0x801561E8 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801561F4;
                p.r[5] = p.r[19].wrapping_add(0x00000040);
                p.pc = 0x80149970; return;
            }
            0x801561F4 => {
                p.cycles += 2;
                p.r[31] = 0x801561FC;
                p.r[4] = p.r[17];
                p.pc = 0x80140410; return;
            }
            0x801561FC => {
                p.cycles += 2;
                p.r[31] = 0x80156204;
                p.r[4] = p.r[17];
                p.pc = 0x801404A0; return;
            }
            0x80156204 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80156210;
                p.r[5] = p.r[19].wrapping_add(0x00000060);
                p.pc = 0x80149970; return;
            }
            0x80156210 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                p.r[31] = 0x80156238;
                p.pc = 0x8014A274; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80156238(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80156238 => {
                cyc += 21;
                p.r[3] = p.r32(p.r[21]);
                p.r[5] = p.r32(p.r[21]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8015628C;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x8014A25C; return;
            }
            0x8015628C => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000CC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[29] = p.r[29].wrapping_add(0x000000D0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801562B8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801562D4 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[5] << 2;
                cur_pc = if b_taken { 0x8015630C } else { 0x801562DC };
            }
            0x801562DC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015630C } else { 0x801562F8 };
            }
            0x801562F8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[4]);
                cur_pc = 0x8015633C;
            }
            0x8015630C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015633C } else { 0x8015632C };
            }
            0x8015632C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[3]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x8015633C;
            }
            0x8015633C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156344 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000FFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000408), p.r[16]);
                p.w32(p.r[16], p.r[17]);
                p.w32(p.r[28].wrapping_add(0x00000414), p.r[5]);
                p.r[31] = 0x80156370;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80156370 => {
                cyc += 6;
                p.w32(p.r[28].wrapping_add(0x0000040C), p.r[2]);
                p.w32(p.r[2], p.r[17]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000040C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80156388;
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x80156388 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801563A0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180DDC;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801563BC => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180DDC;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015640C } else { 0x801563DC };
            }
            0x801563DC => {
                cyc += 12;
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[4]);
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x8015640C;
            }
            0x8015640C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156414 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r32(p.r[5]);
                p.r[6] = 0x00000008;
                p.r[31] = 0x8015643C;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8015643C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015644C => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156468 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156484 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r32(p.r[5]);
                p.r[6] = 0x0000000C;
                p.r[31] = 0x801564AC;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x801564AC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801564BC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801564D8 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[5] = p.r[5] << 2;
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80156518 } else { 0x80156504 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156504(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80156504 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[4]);
                p.r[5] = p.r[3];
                p.r[6] = 0x00000008;
                p.r[31] = 0x80156518;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80156518 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156528 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[5] = p.r[5] << 2;
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156568 } else { 0x80156554 };
            }
            0x80156554 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[4]);
                p.r[5] = p.r[3];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80156568;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80156568 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156578 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181110;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015659C => {
                cyc += 11;
                p.r[8] = 0x00000000;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80181118;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80181110;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE51, p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE52, p.r[5]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE53, p.r[6]);
                cur_pc = 0x801565C8;
            }
            0x801565C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801565F8 } else { 0x801565D8 };
            }
            0x801565D8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[7]);
                                p.w8(p.r[2].wrapping_add(0x00000029), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x0000002A), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x0000002B), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x000000A9), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x000000AA), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x000000AB), p.r[6] as u8);
                cur_pc = 0x801565F8;
            }
            0x801565F8 => {
                cyc += 5;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801565C8 } else { 0x8015660C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015660C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156614 => {
                cyc += 32;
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
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[5], p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[6], p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156694 => {
                cyc += 7;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A51A8;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801566B0 => {
                cyc += 5;
                p.r[4] = p.r[4] << 5;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A51C0;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801566C4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x801566EC } else { 0x801566D0 };
            }
            0x801566D0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801566D0 } else { 0x801566EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801566EC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801566F8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.r[3] = 0x80180000;
                p.r[3] = 0x80181110;
                p.r[2] = p.r[19] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[20] = p.r32(p.r[2]);
                p.r[31] = 0x80156738;
                p.r[16] = p.r[6];
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x80156738 => {
                cyc += 4;
                p.r[17] = p.r[2];
                p.w32(p.r[17].wrapping_add(0x00000014), 0u32);
                let b_taken = p.r[16] != 0u32;
                p.r[3] = 0x00001000;
                cur_pc = if b_taken { 0x80156780 } else { 0x80156748 };
            }
            0x80156748 => {
                cyc += 14;
                p.r[2] = 0xFFFFF000;
                p.w32(p.r[17].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[18]);
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000028), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000030), p.r[3] as u16);
                cur_pc = 0x801567B0;
            }
            0x80156780 => {
                cyc += 12;
                p.r[2] = 0xFFFFF000;
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002E), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000030), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000001C), 0u32);
                cur_pc = 0x801567B0;
            }
            0x801567B0 => {
                cyc += 2;
                p.r[31] = 0x801567B8;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A274; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801567b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801567B8 => {
                cyc += 25;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181120;
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                p.r[3] = p.r32(p.r[3]);
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8015681C;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x8014A25C; return;
            }
            0x8015681C => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[5] = p.r[20].wrapping_add(0x00000040);
                p.r[31] = 0x8015682C;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x8015682C => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000060);
                p.r[5] = p.r[20].wrapping_add(0x00000060);
                p.r[31] = 0x8015683C;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x801566C4; return;
            }
            0x8015683C => {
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
            0x80156860 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000414));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015686C => {
                cyc += 2;
                cur_pc = 0x80156884;
            }
            0x80156874 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4], p.r[2]);
                cur_pc = 0x80156884;
            }
            0x80156884 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156874 } else { 0x80156898 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156898 => {
                cyc += 2;
                cur_pc = 0x801568B0;
            }
            0x801568A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4], p.r[2]);
                cur_pc = 0x801568B0;
            }
            0x801568B0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801568DC } else { 0x801568C4 };
            }
            0x801568C4 => {
                cyc += 2;
                cur_pc = 0x801568A0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801568CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x801568DC;
            }
            0x801568DC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801568CC } else { 0x801568F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801568F0 => {
                cyc += 2;
                cur_pc = 0x80156908;
            }
            0x801568F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80156908;
            }
            0x80156908 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156934 } else { 0x8015691C };
            }
            0x8015691C => {
                cyc += 2;
                cur_pc = 0x801568F8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156924 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x80156934;
            }
            0x80156934 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156924 } else { 0x80156948 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156948 => {
                cyc += 2;
                cur_pc = 0x80156960;
            }
            0x80156950 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x80156960;
            }
            0x80156960 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80156950 } else { 0x80156974 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156974 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015697c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015697C => {
                cyc += 2;
                cur_pc = 0x80156994;
            }
            0x80156984 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4], p.r[2] as u16);
                cur_pc = 0x80156994;
            }
            0x80156994 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156984 } else { 0x801569B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801569B0 => {
                cyc += 2;
                cur_pc = 0x801569C8;
            }
            0x801569B8 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4], p.r[2] as u16);
                cur_pc = 0x801569C8;
            }
            0x801569C8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801569FC } else { 0x801569E4 };
            }
            0x801569E4 => {
                cyc += 2;
                cur_pc = 0x801569B8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801569EC => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000002), p.r[2] as u16);
                cur_pc = 0x801569FC;
            }
            0x801569FC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801569EC } else { 0x80156A18 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156A18 => {
                cyc += 2;
                cur_pc = 0x80156A30;
            }
            0x80156A20 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000002), p.r[2] as u16);
                cur_pc = 0x80156A30;
            }
            0x80156A30 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156A64 } else { 0x80156A4C };
            }
            0x80156A4C => {
                cyc += 2;
                cur_pc = 0x80156A20;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156A54 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x80156A64;
            }
            0x80156A64 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156A54 } else { 0x80156A80 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156A80 => {
                cyc += 2;
                cur_pc = 0x80156A98;
            }
            0x80156A88 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x80156A98;
            }
            0x80156A98 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80156A88 } else { 0x80156AB4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156AB4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156ABC => {
                cyc += 2;
                cur_pc = 0x80156AD4;
            }
            0x80156AC4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4], p.r[2]);
                cur_pc = 0x80156AD4;
            }
            0x80156AD4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156AC4 } else { 0x80156AE8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156AE8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80156B00; return;
            }
            0x80156AF0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = 0x80156B00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156b00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80156B00 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80156AF0; return; }
                cur_pc = 0x80156B14;
            }
            0x80156B14 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156B1C => {
                cyc += 2;
                cur_pc = 0x80156B34;
            }
            0x80156B24 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4], p.r[2] as u16);
                cur_pc = 0x80156B34;
            }
            0x80156B34 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156B24 } else { 0x80156B50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156B50 => {
                cyc += 2;
                cur_pc = 0x80156B68;
            }
            0x80156B58 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4], p.r[2] as u16);
                cur_pc = 0x80156B68;
            }
            0x80156B68 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80156B58 } else { 0x80156B84 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156B84 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156B8C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = if (p.r[16] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = if b_taken { 0x80156BB8 } else { 0x80156BA4 };
            }
            0x80156BA4 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 1025 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80156BBC } else { 0x80156BB0 };
            }
            0x80156BB0 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF000);
                cur_pc = 0x80156BD4;
            }
            0x80156BB8 => {
                cyc += 1;
                p.r[2] = if (p.r[16] as i32) < 1025 { 1 } else { 0 };
                cur_pc = 0x80156BBC;
            }
            0x80156BBC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[16], p.r[6]);
                cur_pc = if b_taken { 0x80156BD8 } else { 0x80156BC4 };
            }
            0x80156BC4 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80156BD8 } else { 0x80156BD0 };
            }
            0x80156BD0 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00001000);
                cur_pc = 0x80156BD4;
            }
            0x80156BD4 => {
                cyc += 1;
                p.op_mult(p.r[16], p.r[6]);
                cur_pc = 0x80156BD8;
            }
            0x80156BD8 => {
                cyc += 15;
                p.r[3] = p.lo;
                p.r[2] = 0x00000064;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[2] = 0x51EB851F;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80156C14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015532C; return;
            }
            0x80156C14 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[16]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = 0x88888889;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80156C58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x80156C58 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156C70 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.op_mult(p.r[17], p.r[6]);
                p.r[4] = p.lo;
                p.r[2] = 0x00000064;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[3] = 0x51EB851F;
                p.r[2] = p.r[4].wrapping_add(p.r[8]);
                p.op_mult(p.r[2], p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[16] = ((p.r[7] as i32) >> 5) as u32;
                p.r[31] = 0x80156CC0;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015532C; return;
            }
            0x80156CC0 => {
                cyc += 18;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.op_mult(p.r[16], p.r[2]);
                p.r[16] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = 0x88888889;
                p.op_mult(p.r[16], p.r[2]);
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156D08 => {
                cyc += 30;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x0000007F;
                p.r[2] = 0x00000018;
                p.w32(p.r[28].wrapping_add(0x00000470), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000460), p.r[2]);
                p.r[2] = 0x0000002D;
                p.w32(p.r[28].wrapping_add(0x0000045C), p.r[2]);
                p.r[2] = 0x00000063;
                p.w32(p.r[28].wrapping_add(0x00000434), p.r[2]);
                p.r[2] = 0x00000080;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000458), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000454), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000044C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000448), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000440), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x0000043C), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000042C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000428), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000041C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000418), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000468), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000430), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000424), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000420), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000450), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000444), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000438), p.r[3]);
                p.r[31] = 0x80156D80;
                p.cycles = cyc; p.pc = 0x8015700C; return;
            }
            0x80156D80 => {
                cyc += 3;
                p.r[4] = p.r8(p.r[28].wrapping_add(0x00000460)) as u32;
                p.r[31] = 0x80156D8C;
                p.cycles = cyc; p.pc = 0x801583C8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156d8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80156D8C => {
                cyc += 2;
                p.r[31] = 0x80156D94;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015D640; return;
            }
            0x80156D94 => {
                cyc += 2;
                p.r[31] = 0x80156D9C;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80157DD4; return;
            }
            0x80156D9C => {
                cyc += 2;
                p.r[31] = 0x80156DA4;
                p.cycles = cyc; p.pc = 0x80157380; return;
            }
            0x80156DA4 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000458)) as i16 as i32) as u32;
                p.r[31] = 0x80156DB0;
                p.r[5] = p.r[4];
                p.cycles = cyc; p.pc = 0x80156EA8; return;
            }
            0x80156DB0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000474));
                p.r[31] = 0x80156DBC;
                p.cycles = cyc; p.pc = 0x80156E08; return;
            }
            0x80156DBC => {
                cyc += 2;
                p.r[31] = 0x80156DC4;
                p.cycles = cyc; p.pc = 0x801583B8; return;
            }
            0x80156DC4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000045C));
                p.r[31] = 0x80156DD0;
                p.cycles = cyc; p.pc = 0x8015D5F0; return;
            }
            0x80156DD0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156DE0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80156DF0;
                p.cycles = cyc; p.pc = 0x80157F48; return;
            }
            0x80156DF0 => {
                cyc += 2;
                p.r[31] = 0x80156DF8;
                p.cycles = cyc; p.pc = 0x8015704C; return;
            }
            0x80156DF8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156E08 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[16] = p.r[4];
                p.r[31] = 0x80156E20;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8015D7F8; return;
            }
            0x80156E20 => {
                cyc += 5;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[3] = 0x00000081;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80156E38 } else { 0x80156E34 };
            }
            0x80156E34 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80156E34); return;
            }
            0x80156E38 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80156E50 } else { 0x80156E44 };
            }
            0x80156E44 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80156E50 } else { 0x80156E4C };
            }
            0x80156E4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80156E4C); return;
            }
            0x80156E50 => {
                cyc += 8;
                p.r[2] = p.lo;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80156E74 } else { 0x80156E70 };
            }
            0x80156E70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80156E70); return;
            }
            0x80156E74 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80156E8C } else { 0x80156E80 };
            }
            0x80156E80 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80156E8C } else { 0x80156E88 };
            }
            0x80156E88 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80156E88); return;
            }
            0x80156E8C => {
                cyc += 7;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156EA8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[2] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x80156EE8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801482CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156ee8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80156EE8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80156EF8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80156F0C;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x80156F0C => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80156F24 } else { 0x80156F14 };
            }
            0x80156F14 => {
                cyc += 2;
                p.r[31] = 0x80156F1C;
                p.cycles = cyc; p.pc = 0x8015D408; return;
            }
            0x80156F1C => {
                cyc += 2;
                p.r[6] = 0x1F800000;
                cur_pc = 0x80156F30;
            }
            0x80156F24 => {
                cyc += 2;
                p.r[31] = 0x80156F2C;
                p.cycles = cyc; p.pc = 0x8015D4A4; return;
            }
            0x80156F2C => {
                cyc += 1;
                p.r[6] = 0x1F800000;
                cur_pc = 0x80156F30;
            }
            0x80156F30 => {
                cyc += 4;
                p.r[6] = p.r[6] | 0x1C00;
                p.r[4] = 0x00000000;
                p.r[7] = 0x80180000;
                p.r[7] = 0x8017F004;
                cur_pc = 0x80156F40;
            }
            0x80156F40 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                p.r[3] = p.r[7];
                cur_pc = 0x80156F48;
            }
            0x80156F48 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = if (p.r[5] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80156F48 } else { 0x80156F64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156F64 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80156F40 } else { 0x80156F74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156F74 => {
                cyc += 5;
                p.r[6] = 0x1F800000;
                p.r[6] = 0x1F801D80;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F014;
                cur_pc = 0x80156F88;
            }
            0x80156F88 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80156F88 } else { 0x80156FA4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156FA4 => {
                cyc += 2;
                p.r[31] = 0x80156FAC;
                p.r[4] = 0x00000018;
                p.cycles = cyc; p.pc = 0x8015A560; return;
            }
            0x80156FAC => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[3] = 0x80200000;
                p.r[3] = 0x801FA444;
                cur_pc = 0x80156FB8;
            }
            0x80156FB8 => {
                cyc += 2;
                p.r[4] = 0x0000000F;
                p.r[2] = p.r[3].wrapping_add(0x0000003C);
                cur_pc = 0x80156FC0;
            }
            0x80156FC0 => {
                cyc += 4;
                p.w32(p.r[2], 0u32);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                cur_pc = if b_taken { 0x80156FC0 } else { 0x80156FD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156FD0 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000040);
                cur_pc = if b_taken { 0x80156FB8 } else { 0x80156FE0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80156FE0 => {
                cyc += 11;
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB52, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015700C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015701C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80156EF8; return;
            }
            0x8015701C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015702C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015703C;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80156EF8; return;
            }
            0x8015703C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015704C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015705C;
                p.cycles = cyc; p.pc = 0x8015D428; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015705c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015705C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015706C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC10];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80157088 } else { 0x80157080 };
            }
            0x80157080 => {
                cyc += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80157088;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157088 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC0F];
                                let j_tgt = p.r[2];
                p.r[31] = 0x8015709C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015709C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801570AC => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC12];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x801570D4 } else { 0x801570C0 };
            }
            0x801570C0 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC12, p.r[2]);
                cur_pc = 0x801570EC;
            }
            0x801570D4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC0F];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC12, 0u32);
                let j_tgt = p.r[2];
                p.r[31] = 0x801570EC;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801570EC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801570FC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = 0x00000000;
                p.r[3] = 0x00000003;
                cur_pc = 0x80157114;
            }
            0x80157114 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = if b_taken { 0x80157114 } else { 0x80157120 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80157120 => {
                cyc += 16;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017F044;
                p.w8_ram(0x5FC11, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC10, 0u32);
                p.r[2] = 0x00000006;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 16, p.r[2] as u8);
                p.r[17] = 0xF2000000;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC0D];
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = 0xF2000002;
                cur_pc = if b_taken { 0x801571D8 } else { 0x80157160 };
            }
            0x80157160 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015717C } else { 0x8015716C };
            }
            0x8015716C => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x80157198 } else { 0x80157174 };
            }
            0x80157174 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801571E0; return;
            }
            0x8015717C => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x801571D0 } else { 0x80157188 };
            }
            0x80157188 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801571A8 } else { 0x80157190 };
            }
            0x80157190 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801571E0; return;
            }
            0x80157198 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 16, p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8015736C; return;
            }
            0x801571A8 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 16, 0u32 as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801571C0 } else { 0x801571B8 };
            }
            0x801571B8 => {
                cyc += 2;
                p.w8(p.r[5], p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8015728C; return;
            }
            0x801571C0 => {
                cyc += 4;
                p.r[17] = 0xF2000000;
                p.r[17] = 0xF2000003;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015728C; return;
            }
            0x801571D0 => {
                cyc += 2;
                p.r[16] = 0x000089D0;
                p.cycles = cyc; p.pc = 0x8015728C; return;
            }
            0x801571D8 => {
                cyc += 2;
                p.r[16] = 0x000044E8;
                p.cycles = cyc; p.pc = 0x8015728C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801571e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801571E0 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017F038;
                p.r[2] = p.ram[0x5FC0E];
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015736C; return; }
                cur_pc = 0x801571F8;
            }
            0x801571F8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0xFFFFFFFC));
                                p.r[2] = if (p.r[3] as i32) < 70 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00200000;
                cur_pc = if b_taken { 0x80157250 } else { 0x8015720C };
            }
            0x8015720C => {
                cyc += 4;
                p.r[2] = p.r[2] | 0x4CC0;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80157220 } else { 0x8015721C };
            }
            0x8015721C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015721C); return;
            }
            0x80157220 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80157238 } else { 0x8015722C };
            }
            0x8015722C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80157238 } else { 0x80157234 };
            }
            0x80157234 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80157234); return;
            }
            0x80157238 => {
                cyc += 6;
                p.r[2] = p.lo;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[3] as u8);
                cur_pc = 0x80157284;
            }
            0x80157250 => {
                cyc += 5;
                p.r[2] = 0x00400000;
                p.r[2] = 0x00409980;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80157268 } else { 0x80157264 };
            }
            0x80157264 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80157264); return;
            }
            0x80157268 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80157280 } else { 0x80157274 };
            }
            0x80157274 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80157280 } else { 0x8015727C };
            }
            0x8015727C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015727C); return;
            }
            0x80157280 => {
                cyc += 1;
                p.r[2] = p.lo;
                cur_pc = 0x80157284;
            }
            0x80157284 => {
                cyc += 2;
                                p.r[16] = p.r[2];
                cur_pc = 0x8015728C;
            }
            0x8015728C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC11] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801572C0 } else { 0x801572A0 };
            }
            0x801572A0 => {
                cyc += 2;
                p.r[31] = 0x801572A8;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x801572A8 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5FC0F];
                p.r[31] = 0x801572B8;
                p.cycles = cyc; p.pc = 0x80145380; return;
            }
            0x801572B8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80157364; return;
            }
            0x801572C0 => {
                cyc += 2;
                p.r[31] = 0x801572C8;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x801572C8 => {
                cyc += 2;
                p.r[31] = 0x801572D0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015558C; return;
            }
            0x801572D0 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[16] & 0xFFFF;
                p.r[31] = 0x801572E0;
                p.r[6] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80155444; return;
            }
            0x801572E0 => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = (p.ram[0x5FC11] >> 16) & 0xFF;
                                let b_taken = p.r[4] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80157328; return; }
                cur_pc = 0x801572F4;
            }
            0x801572F4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80157300;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157300(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80157300 => {
                cyc += 8;
                p.r[4] = 0x80180000;
                p.r[4] = (p.ram[0x5FC11] >> 16) & 0xFF;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC10, p.r[2]);
                p.r[5] = 0x80150000;
                p.r[5] = 0x8015706C;
                p.r[31] = 0x80157320;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80157320 => {
                cyc += 2;
                cur_pc = 0x80157364;
            }
            0x80157328 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5FC11] >> 8) & 0xFF;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80157354 } else { 0x8015733C };
            }
            0x8015733C => {
                cyc += 4;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FC0F];
                p.r[31] = 0x8015734C;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x8015734C => {
                cyc += 2;
                cur_pc = 0x80157364;
            }
            0x80157354 => {
                cyc += 4;
                p.r[5] = 0x80150000;
                p.r[5] = 0x801570AC;
                p.r[31] = 0x80157364;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80157364 => {
                cyc += 2;
                p.r[31] = 0x8015736C;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x8015736C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157380 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80157390;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801570FC; return;
            }
            0x80157390 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801573A0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801573B0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801570FC; return;
            }
            0x801573B0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801573C0 => {
                cyc += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x801575D8; return; }
                cur_pc = 0x801573EC;
            }
            0x801573EC => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[31] = 0x801573FC;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015AD64; return;
            }
            0x801573FC => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = (p.ram[0x7EB11] as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801575D0; return; }
                cur_pc = 0x80157410;
            }
            0x80157410 => {
                cyc += 2;
                p.r[20] = 0x80200000;
                p.r[20] = 0x801FA3C4;
                cur_pc = 0x80157418;
            }
            0x80157418 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB52];
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[18] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801575B8; return; }
                cur_pc = 0x80157434;
            }
            0x80157434 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = (p.ram[0x7EB13] as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801575B8; return; }
                cur_pc = 0x80157448;
            }
            0x80157448 => {
                cyc += 2;
                p.r[19] = p.r[20];
                p.r[17] = 0x00000000;
                cur_pc = 0x80157450;
            }
            0x80157450 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x80157518; return; }
                cur_pc = 0x80157470;
            }
            0x80157470 => {
                cyc += 2;
                p.r[31] = 0x80157478;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80157D40; return;
            }
            0x80157478 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x801574A0 } else { 0x80157498 };
            }
            0x80157498 => {
                cyc += 2;
                p.r[31] = 0x801574A0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801575F8; return;
            }
            0x801574A0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = if b_taken { 0x801574C8 } else { 0x801574C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801574c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801574C0 => {
                cyc += 2;
                p.r[31] = 0x801574C8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80157960; return;
            }
            0x801574C8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x40;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x801574F0 } else { 0x801574E8 };
            }
            0x801574E8 => {
                cyc += 2;
                p.r[31] = 0x801574F0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801581BC; return;
            }
            0x801574F0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80157518 } else { 0x80157510 };
            }
            0x80157510 => {
                cyc += 2;
                p.r[31] = 0x80157518;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801581BC; return;
            }
            0x80157518 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80157540 } else { 0x80157538 };
            }
            0x80157538 => {
                cyc += 2;
                p.r[31] = 0x80157540;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80157C40; return;
            }
            0x80157540 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80157568 } else { 0x80157560 };
            }
            0x80157560 => {
                cyc += 2;
                p.r[31] = 0x80157568;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80157D6C; return;
            }
            0x80157568 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x801575A0 } else { 0x80157588 };
            }
            0x80157588 => {
                cyc += 2;
                p.r[31] = 0x80157590;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80157FF8; return;
            }
            0x80157590 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000090), 0u32);
                cur_pc = 0x801575A0;
            }
            0x801575A0 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = (p.ram[0x7EB13] as i16 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x000000AC);
                if b_taken { p.cycles = cyc; p.pc = 0x80157450; return; }
                cur_pc = 0x801575B8;
            }
            0x801575B8 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = (p.ram[0x7EB11] as i16 as i32) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x80157418; return; }
                cur_pc = 0x801575D0;
            }
            0x801575D0 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                cur_pc = 0x801575D8;
            }
            0x801575D8 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801575F8 => {
                cyc += 33;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[7] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[8] = ((p.r[3] as i32) >> 16) as u32;
                p.r[6] = 0x80200000;
                p.r[6] = 0x801FA3C4;
                p.r[3] = p.r[8] << 2;
                p.r[19] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[3] = p.r32(p.r[19]);
                p.r[17] = p.r[2] << 2;
                p.r[21] = p.r[4];
                p.r[18] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[20] = p.r[5];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[2]);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x801577A0; return; }
                cur_pc = 0x8015767C;
            }
            0x8015767C => {
                cyc += 3;
                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x8015768C } else { 0x80157688 };
            }
            0x80157688 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80157688); return;
            }
            0x8015768C => {
                cyc += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x80157920; return; }
                cur_pc = 0x8015769C;
            }
            0x8015769C => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801578B0; return; }
                cur_pc = 0x801576AC;
            }
            0x801576AC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                if b_taken { p.cycles = cyc; p.pc = 0x80157768; return; }
                cur_pc = 0x801576C8;
            }
            0x801576C8 => {
                cyc += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801576DC;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x801576DC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[21] << 16;
                p.cycles = cyc; p.pc = if b_taken { 0x8015770C } else { 0x801576F4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801576f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801576F4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[6] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80157814 } else { 0x8015770C };
            }
            0x8015770C => {
                cyc += 9;
                p.r[16] = p.r[20] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0x0000007F;
                p.r[6] = 0x0000007F;
                p.r[31] = 0x80157730;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157730 => {
                cyc += 14;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801578A0;
            }
            0x80157768 => {
                cyc += 6;
                p.r[4] = p.r[7] << 8;
                p.r[4] = p.r[4] | p.r[8];
                p.r[5] = 0x0000007F;
                p.r[6] = 0x0000007F;
                p.r[31] = 0x80157780;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157780 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[19]);
                                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFEF;
                p.r[2] = p.r[2] & p.r[4];
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                cur_pc = 0x801578B0;
            }
            0x801577A0 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[7] << 8;
                cur_pc = if b_taken { 0x801578B0 } else { 0x801577B0 };
            }
            0x801577B0 => {
                cyc += 8;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16];
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x801577D0;
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x801577D0 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80157884 } else { 0x801577E0 };
            }
            0x801577E0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                                p.r[5] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80157824 } else { 0x801577FC };
            }
            0x801577FC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[6] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 16;
                cur_pc = if b_taken { 0x80157828 } else { 0x80157814 };
            }
            0x80157814 => {
                cyc += 2;
                p.r[31] = 0x8015781C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x8015781C => {
                cyc += 2;
                cur_pc = 0x801578B0;
            }
            0x80157824 => {
                cyc += 1;
                p.r[16] = p.r[20] << 16;
                cur_pc = 0x80157828;
            }
            0x80157828 => {
                cyc += 9;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = p.r[21] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0x0000007F;
                p.r[6] = 0x0000007F;
                p.r[31] = 0x8015784C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x8015784C => {
                cyc += 14;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801578A0;
            }
            0x80157884 => {
                cyc += 4;
                p.r[5] = 0x0000007F;
                p.r[6] = 0x0000007F;
                p.r[31] = 0x80157894;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157894 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                cur_pc = 0x801578A0;
            }
            0x801578A0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFEF;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                cur_pc = 0x801578B0;
            }
            0x801578B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20] << 16;
                cur_pc = if b_taken { 0x801578D0 } else { 0x801578C0 };
            }
            0x801578C0 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] << 16;
                cur_pc = if b_taken { 0x80157920 } else { 0x801578D0 };
            }
            0x801578D0 => {
                cyc += 20;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[21] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFEF;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.r[2] = p.r[20] << 16;
                cur_pc = 0x80157920;
            }
            0x80157920 => {
                cyc += 7;
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[2] | p.r[4];
                p.r[5] = p.r[18].wrapping_add(0x00000078);
                p.r[31] = 0x8015793C;
                p.r[6] = p.r[18].wrapping_add(0x0000007A);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x8015793C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157960 => {
                cyc += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[7] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[8] = ((p.r[3] as i32) >> 16) as u32;
                p.r[6] = 0x80200000;
                p.r[6] = 0x801FA3C4;
                p.r[3] = p.r[8] << 2;
                p.r[17] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[3] = p.r32(p.r[17]);
                p.r[16] = p.r[2] << 2;
                p.r[20] = p.r[4];
                p.r[18] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[19] = p.r[5];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[2]);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = p.r[6];
                p.cycles = cyc; p.pc = if b_taken { 0x80157A6C } else { 0x801579E0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801579e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801579E0 => {
                cyc += 3;
                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x801579F0 } else { 0x801579EC };
            }
            0x801579EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801579EC); return;
            }
            0x801579F0 => {
                cyc += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x80157C04; return; }
                cur_pc = 0x80157A00;
            }
            0x80157A00 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80157B94 } else { 0x80157A10 };
            }
            0x80157A10 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                cur_pc = if b_taken { 0x80157B60 } else { 0x80157A2C };
            }
            0x80157A2C => {
                cyc += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80157A40;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x80157A40 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x80157AF0 } else { 0x80157A50 };
            }
            0x80157A50 => {
                cyc += 4;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80157AF0 } else { 0x80157A60 };
            }
            0x80157A60 => {
                cyc += 3;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x80157AE0;
            }
            0x80157A6C => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80157B94 } else { 0x80157A7C };
            }
            0x80157A7C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                cur_pc = if b_taken { 0x80157B60 } else { 0x80157A98 };
            }
            0x80157A98 => {
                cyc += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80157AAC;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x80157AAC => {
                cyc += 6;
                p.r[3] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80157AF0 } else { 0x80157AC4 };
            }
            0x80157AC4 => {
                cyc += 5;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80157AF0 } else { 0x80157AD8 };
            }
            0x80157AD8 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                cur_pc = 0x80157AE0;
            }
            0x80157AE0 => {
                cyc += 2;
                p.r[31] = 0x80157AE8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157AE8 => {
                cyc += 2;
                cur_pc = 0x80157B94;
            }
            0x80157AF0 => {
                cyc += 10;
                p.r[16] = p.r[19] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = p.r[20] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80157B18;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157B18 => {
                cyc += 18;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFDF;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                cur_pc = 0x80157B94;
            }
            0x80157B60 => {
                cyc += 6;
                p.r[4] = p.r[7] << 8;
                p.r[4] = p.r[4] | p.r[8];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80157B78;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015B86C; return;
            }
            0x80157B78 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[17]);
                                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFDF;
                p.r[2] = p.r[2] & p.r[4];
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                cur_pc = 0x80157B94;
            }
            0x80157B94 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19] << 16;
                cur_pc = if b_taken { 0x80157BB4 } else { 0x80157BA4 };
            }
            0x80157BA4 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x80157C04; return; }
                cur_pc = 0x80157BB4;
            }
            0x80157BB4 => {
                cyc += 20;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[20] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFDF;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.r[2] = p.r[19] << 16;
                p.cycles = cyc; p.pc = 0x80157C04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157c04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80157C04 => {
                cyc += 7;
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = p.r[20] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[2] | p.r[4];
                p.r[5] = p.r[18].wrapping_add(0x00000078);
                p.r[31] = 0x80157C20;
                p.r[6] = p.r[18].wrapping_add(0x0000007A);
                p.cycles = cyc; p.pc = 0x8015B9EC; return;
            }
            0x80157C20 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157C40 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[16] = p.r[5] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = 0x801FA3C4;
                p.r[18] = p.r[4] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[16] = p.r[16].wrapping_sub(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = p.r32(p.r[18]);
                p.r[5] = p.r[5] << 8;
                p.r[4] = p.r[5] | p.r[4];
                p.r[31] = 0x80157CA4;
                p.r[17] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x8015BB04; return;
            }
            0x80157CA4 => {
                cyc += 14;
                p.w8(p.r[17].wrapping_add(0x0000002B), 0u32 as u8);
                p.r[2] = p.r32(p.r[18]);
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[3] = 0xFFFFFFFD;
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000090), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157CDC => {
                cyc += 25;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[3] = 0x80200000;
                p.r[3] = 0x801FA3C4;
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[3].wrapping_add(0x0000002B), 0u32 as u8);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFEFF;
                p.r[3] = p.r[3] & p.r[4];
                let j_tgt = p.r[31];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157D40 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80157D5C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015DAF8; return;
            }
            0x80157D5C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157D6C => {
                cyc += 26;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[3] = 0x80200000;
                p.r[3] = 0x801FA3C4;
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[6] = p.r32(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[6].wrapping_add(0x0000002B), p.r[3] as u8);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFF7;
                p.r[3] = p.r[3] & p.r[4];
                let j_tgt = p.r[31];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157DD4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80157DE8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80145E00; return;
            }
            0x80157DE8 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[2] = p.r[16] & 0x1000;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80157E14 } else { 0x80157DF8 };
            }
            0x80157DF8 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0E, p.r[2]);
                p.r[2] = p.r[16] & 0xFFF;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0D, p.r[2]);
                cur_pc = 0x80157E24;
            }
            0x80157E14 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0E, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0D, p.r[16]);
                cur_pc = 0x80157E24;
            }
            0x80157E24 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC0D];
                                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x80157F30; return; }
                cur_pc = 0x80157E3C;
            }
            0x80157E3C => {
                cyc += 3;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000003C;
                if b_taken { p.cycles = cyc; p.pc = 0x80157F20; return; }
                cur_pc = 0x80157E48;
            }
            0x80157E48 => {
                cyc += 8;
                p.r[2] = p.r[3] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D110C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157E68 => {
                cyc += 6;
                p.r[3] = 0x00000032;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[3]);
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x80157EA8 } else { 0x80157E80 };
            }
            0x80157E80 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0D, p.r[3]);
                p.cycles = cyc; p.pc = 0x80157F38; return;
            }
            0x80157E90 => {
                cyc += 5;
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80157EA8 } else { 0x80157EA4 };
            }
            0x80157EA4 => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x80157EA8;
            }
            0x80157EA8 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC0D, p.r[2]);
                p.cycles = cyc; p.pc = 0x80157F38; return;
            }
            0x80157EB8 => {
                cyc += 5;
                p.r[2] = 0x00000078;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                p.cycles = cyc; p.pc = 0x80157F38; return;
            }
            0x80157ECC => {
                cyc += 5;
                p.r[2] = 0x000000F0;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                p.cycles = cyc; p.pc = 0x80157F38; return;
            }
            0x80157EE0 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80157F1C; return; }
                cur_pc = 0x80157EE8;
            }
            0x80157EE8 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000032;
                p.cycles = cyc; p.pc = if b_taken { 0x80157F0C } else { 0x80157EF0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157ef0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80157EF0 => {
                cyc += 2;
                p.r[2] = 0x0000003C;
                cur_pc = 0x80157F20;
            }
            0x80157EF8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80157F1C } else { 0x80157F00 };
            }
            0x80157F00 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x0000003C;
                cur_pc = if b_taken { 0x80157F20 } else { 0x80157F08 };
            }
            0x80157F08 => {
                cyc += 1;
                p.r[2] = 0x00000032;
                cur_pc = 0x80157F0C;
            }
            0x80157F0C => {
                cyc += 4;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                cur_pc = 0x80157F38;
            }
            0x80157F1C => {
                cyc += 1;
                p.r[2] = 0x0000003C;
                cur_pc = 0x80157F20;
            }
            0x80157F20 => {
                cyc += 4;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[2]);
                cur_pc = 0x80157F38;
            }
            0x80157F30 => {
                cyc += 2;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2A8, p.r[3]);
                cur_pc = 0x80157F38;
            }
            0x80157F38 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157F48 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC0E];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80157FE8 } else { 0x80157F5C };
            }
            0x80157F5C => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 8, 0u32 as u8);
                p.r[31] = 0x80157F6C;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x80157F6C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC11] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80157F98 } else { 0x80157F80 };
            }
            0x80157F80 => {
                cyc += 2;
                p.r[31] = 0x80157F88;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145380; return;
            }
            0x80157F88 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 0, 0u32 as u8);
                cur_pc = 0x80157FD4;
            }
            0x80157F98 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5FC11] >> 16) & 0xFF;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000006;
                cur_pc = if b_taken { 0x80157FCC } else { 0x80157FAC };
            }
            0x80157FAC => {
                cyc += 4;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FC10];
                p.r[31] = 0x80157FBC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80157FBC => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC10, 0u32);
                cur_pc = 0x80157FD4;
            }
            0x80157FCC => {
                cyc += 2;
                p.r[31] = 0x80157FD4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80157FD4 => {
                cyc += 2;
                p.r[31] = 0x80157FDC;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x80157FDC => {
                cyc += 3;
                p.r[2] = 0x000000FF;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5FC11, 16, p.r[2] as u8);
                cur_pc = 0x80157FE8;
            }
            0x80157FE8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80157FF8 => {
                cyc += 47;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = 0x801FA3C4;
                p.r[8] = p.r[4] << 2;
                p.r[8] = p.r[8].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[8]);
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[6] = 0xFFFFFFFE;
                p.r[2] = p.r[2] & p.r[6];
                p.w32(p.r[16].wrapping_add(0x00000090), p.r[2]);
                p.r[6] = p.r32(p.r[8]);
                                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[7] = 0xFFFFFFFD;
                p.r[2] = p.r[2] & p.r[7];
                p.w32(p.r[6].wrapping_add(0x00000090), p.r[2]);
                p.r[6] = p.r32(p.r[8]);
                                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[7] = 0xFFFFFFF7;
                p.r[2] = p.r[2] & p.r[7];
                p.w32(p.r[6].wrapping_add(0x00000090), p.r[2]);
                p.r[2] = p.r32(p.r[8]);
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[5] = p.r[5] << 8;
                p.r[4] = p.r[5] | p.r[4];
                p.r[2] = p.r[2] | 0x4;
                p.r[31] = 0x801580B4;
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015BB04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

