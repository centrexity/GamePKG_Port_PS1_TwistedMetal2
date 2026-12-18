// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80161040 {
        if v_pc >= 0x80160004 && v_pc <= 0x801601A4 { f_80160004(p); return; }
        if v_pc >= 0x801601A8 && v_pc <= 0x80160368 { f_801601a8(p); return; }
        if v_pc >= 0x80160378 && v_pc <= 0x80160528 { f_80160378(p); return; }
        if v_pc >= 0x80160530 && v_pc <= 0x80160744 { f_80160530(p); return; }
        if v_pc >= 0x8016074C && v_pc <= 0x80160958 { f_8016074c(p); return; }
        if v_pc >= 0x80160964 && v_pc <= 0x80160B38 { f_80160964(p); return; }
        if v_pc >= 0x80160B98 && v_pc <= 0x80160DB4 { f_80160b98(p); return; }
        if v_pc >= 0x80160DB8 && v_pc <= 0x80160FF0 { f_80160db8(p); return; }
    } else {
        if v_pc < 0x801616FC {
            if v_pc >= 0x80161040 && v_pc <= 0x80161240 { f_80161040(p); return; }
            if v_pc >= 0x80161250 && v_pc <= 0x801613C0 { f_80161250(p); return; }
            if v_pc >= 0x801613E4 && v_pc <= 0x80161524 { f_801613e4(p); return; }
            if v_pc >= 0x80161530 && v_pc <= 0x801616E8 { f_80161530(p); return; }
        } else {
            if v_pc >= 0x801616FC && v_pc <= 0x801618EC { f_801616fc(p); return; }
            if v_pc >= 0x801618FC && v_pc <= 0x80161A58 { f_801618fc(p); return; }
            if v_pc >= 0x80161B18 && v_pc <= 0x80161D9C { f_80161b18(p); return; }
            if v_pc >= 0x80161DB0 && v_pc <= 0x80161EE8 { f_80161db0(p); return; }
            if v_pc >= 0x80161EF0 && v_pc <= 0x80161FE8 { f_80161ef0(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80160004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160004 => {
                cyc += 21;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = 0x00000000;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[3] as u16);
                cur_pc = 0x80160058;
            }
            0x80160058 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016006C => {
                cyc += 4;
                p.r[3] = 0x00000000;
                p.r[6] = 0xFFFFFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017F478;
                cur_pc = 0x8016007C;
            }
            0x8016007C => {
                cyc += 5;
                p.w32(p.r[5], p.r[6]);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8016007C } else { 0x80160090 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160090 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[5] = p.r[4];
                cur_pc = 0x80160098;
            }
            0x80160098 => {
                cyc += 5;
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 45 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80160098 } else { 0x801600AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801600AC => {
                cyc += 7;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x000000BC), 0u32);
                p.w32(p.r[4].wrapping_add(0x000000C0), 0u32);
                p.w32(p.r[4].wrapping_add(0x000000C4), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801600C8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000BC));
                p.r[3] = 0x00000000;
                cur_pc = 0x801600D8;
            }
            0x801600D8 => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x000004DC), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004DC));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801600F8 } else { 0x801600EC };
            }
            0x801600EC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = 0x801600D8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801600F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000C4));
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80160110 } else { 0x80160108 };
            }
            0x80160108 => {
                cyc += 2;
                p.r[31] = 0x80160110;
                p.cycles = cyc; p.pc = 0x8016014C; return;
            }
            0x80160110 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160120 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000BC));
                cur_pc = 0x80160124;
            }
            0x80160124 => {
                cyc += 3;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160144 } else { 0x80160130 };
            }
            0x80160130 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x80160144 } else { 0x80160138 };
            }
            0x80160138 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                cur_pc = 0x80160124;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160144 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016014C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8016015C;
                p.cycles = cyc; p.pc = 0x8016016C; return;
            }
            0x8016015C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016016C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160174 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000020));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60398];
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801601FC; return; }
                cur_pc = 0x80160194;
            }
            0x80160194 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801601A8; return; }
                cur_pc = 0x801601A4;
            }
            0x801601A4 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x000000B8), 0u32);
                p.cycles = cyc; p.pc = 0x801601A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801601a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801601A8 => {
                cyc += 16;
                p.w32(p.r[5].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < 46 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801601FC } else { 0x801601E8 };
            }
            0x801601E8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                cur_pc = 0x801601FC;
            }
            0x801601FC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160204 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8016021C } else { 0x80160214 };
            }
            0x80160214 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x000000B8), 0u32);
                p.r[2] = 0x00000001;
                cur_pc = 0x8016021C;
            }
            0x8016021C => {
                cyc += 16;
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < 46 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160270 } else { 0x8016025C };
            }
            0x8016025C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                cur_pc = 0x80160270;
            }
            0x80160270 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160278 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                let b_taken = p.r[17] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x801602F8 } else { 0x80160294 };
            }
            0x80160294 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000BC));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801602B0 } else { 0x801602A4 };
            }
            0x801602A4 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[17]);
                cur_pc = 0x801602D8;
            }
            0x801602B0 => {
                cyc += 2;
                p.r[31] = 0x801602B8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80160120; return;
            }
            0x801602B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801602F0 } else { 0x801602C0 };
            }
            0x801602C0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C0));
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C0));
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x801602D8;
            }
            0x801602D8 => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x000000C4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C4));
                cur_pc = 0x801602F0;
            }
            0x801602F0 => {
                cyc += 2;
                p.r[31] = 0x801602F8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801600C8; return;
            }
            0x801602F8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160310 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8016032C;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x80160120; return;
            }
            0x8016032C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80160408; return; }
                cur_pc = 0x80160334;
            }
            0x80160334 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80160350 } else { 0x80160344 };
            }
            0x80160344 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[3] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x80160350;
            }
            0x80160350 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80160368 } else { 0x80160358 };
            }
            0x80160358 => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x000000BC), 0u32);
                p.w32(p.r[17].wrapping_add(0x000000C0), 0u32);
                p.cycles = cyc; p.pc = 0x801603F4; return;
            }
            0x80160368 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80160398 } else { 0x80160378 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160378(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160378 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[17].wrapping_add(0x000000BC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[2].wrapping_add(0x00000014), 0u32);
                cur_pc = 0x801603F0;
            }
            0x80160398 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801603CC } else { 0x801603A8 };
            }
            0x801603A8 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[17].wrapping_add(0x000000C0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[2].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                cur_pc = 0x801603F4;
            }
            0x801603CC => {
                cyc += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                cur_pc = 0x801603F0;
            }
            0x801603F0 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x801603F4;
            }
            0x801603F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000000C4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                cur_pc = 0x80160408;
            }
            0x80160408 => {
                cyc += 2;
                p.r[31] = 0x80160410;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801600C8; return;
            }
            0x80160410 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160428 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000B8));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] == p.r[2];
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x80160528 } else { 0x80160454 };
            }
            0x80160454 => {
                cyc += 1;
                p.r[18] = p.r[17];
                cur_pc = 0x80160458;
            }
            0x80160458 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[19] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160528 } else { 0x8016046C };
            }
            0x8016046C => {
                cyc += 6;
                p.r[16] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x801604A8 } else { 0x80160484 };
            }
            0x80160484 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801604A4;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801604A4 => {
                cyc += 1;
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                cur_pc = 0x801604A8;
            }
            0x801604A8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x801604E0 } else { 0x801604B0 };
            }
            0x801604B0 => {
                cyc += 2;
                p.r[31] = 0x801604B8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160310; return;
            }
            0x801604B8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801604D8;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801604D8 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = 0x80160520;
            }
            0x801604E0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8016051C } else { 0x801604F0 };
            }
            0x801604F0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160510;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160510 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8016051C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160278; return;
            }
            0x8016051C => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = 0x80160520;
            }
            0x80160520 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x80160458;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160528 => {
                cyc += 2;
                p.r[31] = 0x80160530;
                p.cycles = cyc; p.pc = 0x80161318; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160530(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160530 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000BC));
                                p.w32(p.r[28].wrapping_add(0x0000077C), p.r[2]);
                cur_pc = 0x8016053C;
            }
            0x8016053C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000077C));
                                let b_taken = p.r[5] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80160590 } else { 0x8016054C };
            }
            0x8016054C => {
                cyc += 10;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x00000780), p.r[5]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000028)) as u32;
                p.w32(p.r[28].wrapping_add(0x0000077C), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160574;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160574 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8016053C } else { 0x8016057C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8016057C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000780));
                p.r[31] = 0x80160588;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80160310; return;
            }
            0x80160588 => {
                cyc += 2;
                cur_pc = 0x8016053C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160590 => {
                cyc += 9;
                p.w32(p.r[17].wrapping_add(0x000000B8), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801605B4 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000BC));
                                p.w32(p.r[28].wrapping_add(0x00000784), p.r[2]);
                cur_pc = 0x801605D0;
            }
            0x801605D0 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000784));
                                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x80160628 } else { 0x801605E0 };
            }
            0x801605E0 => {
                cyc += 6;
                p.w32(p.r[28].wrapping_add(0x00000788), p.r[5]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.w32(p.r[28].wrapping_add(0x00000784), p.r[2]);
                p.r[31] = 0x801605F8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160310; return;
            }
            0x801605F8 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000788));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160620;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160620 => {
                cyc += 2;
                cur_pc = 0x801605D0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160628 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B8));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[16];
                cur_pc = if b_taken { 0x80160650 } else { 0x80160638 };
            }
            0x80160638 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8016063C;
            }
            0x8016063C => {
                cyc += 5;
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 45 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8016063C } else { 0x80160650 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160650 => {
                cyc += 6;
                p.r[4] = p.r[16];
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C0), 0u32);
                p.r[31] = 0x80160668;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x80160668 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160688;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160688 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016069C => {
                cyc += 15;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000018;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F570;
                p.r[2] = 0x00000022;
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[2]);
                p.r[2] = 0x00000023;
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = 0x00000018;
                p.w32(p.r[28].wrapping_add(0x0000050C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004FC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004F8), 0u32);
                cur_pc = 0x801606D8;
            }
            0x801606D8 => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801606D8 } else { 0x801606EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801606EC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801606F8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.r[2] = 0x00000022;
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[2]);
                p.r[2] = 0x00000023;
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = 0x00000018;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x0000050C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004FC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F4), 0u32);
                cur_pc = 0x80160738;
            }
            0x80160738 => {
                cyc += 3;
                p.r[4] = p.r[16] << 16;
                p.r[31] = 0x80160744;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015CBC8; return;
            }
            0x80160744 => {
                cyc += 2;
                p.r[31] = 0x8016074C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801619B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8016074c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8016074C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80160738; return; }
                cur_pc = 0x80160760;
            }
            0x80160760 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x80160764;
            }
            0x80160764 => {
                cyc += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF600), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF604), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF608), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF60C), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF624), 0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000084);
                cur_pc = if b_taken { 0x80160764 } else { 0x801607B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801607B0 => {
                cyc += 8;
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004E4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004E0), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801607D0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x801608DC } else { 0x801607E0 };
            }
            0x801607E0 => {
                cyc += 6;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801608DC } else { 0x801607F8 };
            }
            0x801607F8 => {
                cyc += 8;
                p.r[8] = 0x00000001;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F5D0;
                p.r[2] = p.r[7] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2];
                cur_pc = 0x80160818;
            }
            0x80160818 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF610));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801608C4 } else { 0x80160830 };
            }
            0x80160830 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x80160888 } else { 0x80160850 };
            }
            0x80160850 => {
                cyc += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 2;
                cur_pc = 0x80160860;
            }
            0x80160860 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF610));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801608B8 } else { 0x80160878 };
            }
            0x80160878 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000084);
                cur_pc = if b_taken { 0x80160860 } else { 0x80160888 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80160888 => {
                cyc += 12;
                p.w8(p.r[5].wrapping_add(0x00000025), p.r[7] as u8);
                p.w32(p.r[5].wrapping_add(0x00000040), p.r[8]);
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000054), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000006C), 0u32);
                p.w16(p.r[5].wrapping_add(0x00000052), 0u32 as u16);
                p.w32(p.r[5].wrapping_add(0x00000078), 0u32);
                cur_pc = 0x801608DC;
            }
            0x801608B8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000050C), p.r[3]);
                cur_pc = 0x80160888;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801608C4 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[4] = p.r[4].wrapping_add(0x00000084);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000084);
                cur_pc = if b_taken { 0x80160818 } else { 0x801608DC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801608DC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801608E4 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80160950 } else { 0x801608EC };
            }
            0x801608EC => {
                cyc += 8;
                p.w32(p.r[4].wrapping_add(0x00000040), 0u32);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[2] = p.r[2] << 24;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160910 } else { 0x8016090C };
            }
            0x8016090C => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80160910;
            }
            0x80160910 => {
                cyc += 8;
                p.w32(p.r[28].wrapping_add(0x0000050C), p.r[3]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160940 } else { 0x80160930 };
            }
            0x80160930 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[3] = ((p.r[2] as i32) >> 24) as u32;
                cur_pc = 0x80160940;
            }
            0x80160940 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                cur_pc = 0x80160950;
            }
            0x80160950 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160958 => {
                cyc += 3;
                p.r[3] = p.r[5];
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[6] = p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x80160968 } else { 0x80160964 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160964(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160964 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80160968;
            }
            0x80160968 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160978 } else { 0x80160974 };
            }
            0x80160974 => {
                cyc += 1;
                p.r[3] = 0x00000063;
                cur_pc = 0x80160978;
            }
            0x80160978 => {
                cyc += 23;
                p.r[5] = p.r16(p.r[6].wrapping_add(0x0000005C)) as u32;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0xA57E0000;
                p.r[3] = 0xA57EB503;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6037D];
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[3] = p.r[7].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801609D8 } else { 0x801609D4 };
            }
            0x801609D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801609D4); return;
            }
            0x801609D8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801609F0 } else { 0x801609E4 };
            }
            0x801609E4 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x801609F0 } else { 0x801609EC };
            }
            0x801609EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801609EC); return;
            }
            0x801609F0 => {
                cyc += 15;
                p.r[4] = p.lo;
                                p.w8(p.r[6].wrapping_add(0x00000006), p.r[4] as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6037D];
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000006)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[6].wrapping_add(0x00000007), p.r[5] as u8);
                p.w16(p.r[6].wrapping_add(0x00000058), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160A2C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F0));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160A4C } else { 0x80160A3C };
            }
            0x80160A3C => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000004F0), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[4]);
                cur_pc = 0x80160A5C;
            }
            0x80160A4C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004EC));
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                cur_pc = 0x80160A5C;
            }
            0x80160A5C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004F4), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160A74 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160AA4 } else { 0x80160A84 };
            }
            0x80160A84 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160AA4 } else { 0x80160A94 };
            }
            0x80160A94 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                cur_pc = 0x80160B20;
            }
            0x80160AA4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160ACC } else { 0x80160AB4 };
            }
            0x80160AB4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x000004F0), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x0000003C), 0u32);
                cur_pc = 0x80160B1C;
            }
            0x80160ACC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80160AF8 } else { 0x80160ADC };
            }
            0x80160ADC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000003C), 0u32);
                cur_pc = 0x80160B20;
            }
            0x80160AF8 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                p.w32(p.r[3].wrapping_add(0x00000038), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.w32(p.r[3].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x0000003C), 0u32);
                cur_pc = 0x80160B1C;
            }
            0x80160B1C => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000038), 0u32);
                cur_pc = 0x80160B20;
            }
            0x80160B20 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004F4), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160B38 => {
                cyc += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000022), p.r[5] as u8);
                p.w8(p.r[16].wrapping_add(0x00000023), p.r[6] as u8);
                p.w8(p.r[16].wrapping_add(0x00000024), p.r[7] as u8);
                p.w32(p.r[16].wrapping_add(0x0000007C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000080), p.r[3]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000023)) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[7] = p.r[16].wrapping_add(0x00000002);
                p.r[4] = p.r[4] << 24;
                p.r[5] = p.r[5] << 24;
                p.r[6] = p.r[6] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x80160B98;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x80161A0C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160b98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160B98 => {
                cyc += 45;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6037E];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005A), p.r[8] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x6037E];
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_mult(p.r[5], p.r[3]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005E), p.r[8] as u16);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[5], p.r[3]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005C), p.r[8] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160C4C => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6037D];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[7] = p.lo;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80160C80 } else { 0x80160C7C };
            }
            0x80160C7C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80160C7C); return;
            }
            0x80160C80 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80160C98 } else { 0x80160C8C };
            }
            0x80160C8C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80160C98 } else { 0x80160C94 };
            }
            0x80160C94 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80160C94); return;
            }
            0x80160C98 => {
                cyc += 13;
                p.r[3] = p.lo;
                                p.w8(p.r[5], p.r[3] as u8);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6037D];
                p.r[3] = p.r8(p.r[5]) as u32;
                                p.op_mult(p.r[3], p.r[4]);
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.w8(p.r[6], p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160CCC => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160D04 } else { 0x80160CEC };
            }
            0x80160CEC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80160D2C } else { 0x80160CF4 };
            }
            0x80160CF4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160D2C } else { 0x80160CFC };
            }
            0x80160CFC => {
                cyc += 2;
                cur_pc = 0x80160D24;
            }
            0x80160D04 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80160D24 } else { 0x80160D14 };
            }
            0x80160D14 => {
                cyc += 2;
                p.r[31] = 0x80160D1C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80161104; return;
            }
            0x80160D1C => {
                cyc += 2;
                cur_pc = 0x80160D2C;
            }
            0x80160D24 => {
                cyc += 2;
                p.r[31] = 0x80160D2C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160F20; return;
            }
            0x80160D2C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80160E34; return; }
                cur_pc = 0x80160D3C;
            }
            0x80160D3C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80160E34; return; }
                cur_pc = 0x80160D4C;
            }
            0x80160D4C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160D80 } else { 0x80160D5C };
            }
            0x80160D5C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000078));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80160D80 } else { 0x80160D6C };
            }
            0x80160D6C => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80160D78;
                p.r[6] = p.r[29].wrapping_add(0x00000011);
                p.cycles = cyc; p.pc = 0x80160C4C; return;
            }
            0x80160D78 => {
                cyc += 2;
                cur_pc = 0x80160D98;
            }
            0x80160D80 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000011), p.r[2] as u8);
                cur_pc = 0x80160D98;
            }
            0x80160D98 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60380];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80160DB8; return; }
                cur_pc = 0x80160DB4;
            }
            0x80160DB4 => {
                cyc += 1;
                p.r[3] = p.r[4];
                p.cycles = cyc; p.pc = 0x80160DB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160db8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80160DB8 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000011)) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6037C];
                p.r[6] = p.r[2];
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[3] as u8);
                cur_pc = if b_taken { 0x80160DD8 } else { 0x80160DD4 };
            }
            0x80160DD4 => {
                cyc += 1;
                p.r[6] = p.r[4];
                cur_pc = 0x80160DD8;
            }
            0x80160DD8 => {
                cyc += 22;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00000060;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FD2F, p.r[2]);
                p.r[2] = p.r[3] & 0xFF;
                p.r[2] = p.r[2] << 8;
                p.r[3] = p.r[6] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017F4B8;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD33, 16, p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.w32_ram(0x5FD2E, p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.w8(p.r[29].wrapping_add(0x00000011), p.r[6] as u8);
                p.r[2] = p.r[2] << 8;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD34, 0, p.r[2] as u16);
                p.r[31] = 0x80160E30;
                p.cycles = cyc; p.pc = 0x80161C48; return;
            }
            0x80160E30 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000058), 0u32 as u16);
                cur_pc = 0x80160E34;
            }
            0x80160E34 => {
                cyc += 9;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6038A];
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x80160E5C } else { 0x80160E58 };
            }
            0x80160E58 => {
                cyc += 1;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                cur_pc = 0x80160E5C;
            }
            0x80160E5C => {
                cyc += 11;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6038B];
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80160E8C } else { 0x80160E88 };
            }
            0x80160E88 => {
                cyc += 1;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                cur_pc = 0x80160E8C;
            }
            0x80160E8C => {
                cyc += 9;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[5] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x80160EB4 } else { 0x80160EB0 };
            }
            0x80160EB0 => {
                cyc += 1;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                cur_pc = 0x80160EB4;
            }
            0x80160EB4 => {
                cyc += 9;
                                p.w16(p.r[16].wrapping_add(0x00000064), p.r[5] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80160EDC } else { 0x80160ED8 };
            }
            0x80160ED8 => {
                cyc += 1;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                cur_pc = 0x80160EDC;
            }
            0x80160EDC => {
                cyc += 12;
                                p.w16(p.r[16].wrapping_add(0x00000064), p.r[4] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x80160F0C;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015D09C; return;
            }
            0x80160F0C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80160F20 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000054));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80160F5C } else { 0x80160F4C };
            }
            0x80160F4C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801610E4; return; }
                cur_pc = 0x80160F5C;
            }
            0x80160F5C => {
                cyc += 2;
                p.r[31] = 0x80160F64;
                p.cycles = cyc; p.pc = 0x8016120C; return;
            }
            0x80160F64 => {
                cyc += 4;
                p.r[17] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[17] == p.r[2];
                p.r[19] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x801610E4; return; }
                cur_pc = 0x80160F74;
            }
            0x80160F74 => {
                cyc += 13;
                p.r[18] = 0x80180000;
                p.r[18] = 0x8017F4B8;
                p.r[2] = p.r[19] << (p.r[17] & 31);
                p.w32_ram(0x5FD2E, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FD2F, p.r[2]);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD32, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD32, 16, 0u32 as u16);
                p.r[31] = 0x80160FA8;
                p.r[4] = 0x8017F4B8;
                p.cycles = cyc; p.pc = 0x80161C48; return;
            }
            0x80160FA8 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60380];
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80160FC8 } else { 0x80160FC4 };
            }
            0x80160FC4 => {
                cyc += 1;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                cur_pc = 0x80160FC8;
            }
            0x80160FC8 => {
                cyc += 9;
                                p.w8(p.r[16].wrapping_add(0x00000006), p.r[4] as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6037C];
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80160FF0 } else { 0x80160FEC };
            }
            0x80160FEC => {
                cyc += 1;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                cur_pc = 0x80160FF0;
            }
            0x80160FF0 => {
                cyc += 20;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[4] as u8);
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000023)) as u32;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r[17] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[6] = p.r[6] << 24;
                p.r[7] = p.r[7] << 24;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.r[31] = 0x80161040;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015C7D0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161040(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161040 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x80161054;
                p.cycles = cyc; p.pc = 0x801619CC; return;
            }
            0x80161054 => {
                cyc += 24;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00000060;
                p.r[17] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FD2F, p.r[2]);
                p.r[3] = p.r[17] << (p.r[3] & 31);
                p.w32(p.r[18], p.r[3]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 8;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD33, 16, p.r[3] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD33, 16, p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.r[2] = p.r[2] << 8;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5FD34, 0, p.r[2] as u16);
                p.r[31] = 0x801610B4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80161C48; return;
            }
            0x801610B4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x801610D4 } else { 0x801610C4 };
            }
            0x801610C4 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0x00000001;
                p.r[31] = 0x801610D4;
                p.r[5] = p.r[17] << (p.r[5] & 31);
                p.cycles = cyc; p.pc = 0x8015D518; return;
            }
            0x801610D4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F8));
                p.w32(p.r[16].wrapping_add(0x00000054), p.r[19]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004F8), p.r[2]);
                cur_pc = 0x801610E4;
            }
            0x801610E4 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161104 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8016112C } else { 0x80161124 };
            }
            0x80161124 => {
                cyc += 2;
                p.r[31] = 0x8016112C;
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x8016112C => {
                cyc += 2;
                p.r[31] = 0x80161134;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80160F20; return;
            }
            0x80161134 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161148 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[4] = 0x00000001;
                let b_taken = p.r[2] == p.r[4];
                cur_pc = if b_taken { 0x80161178 } else { 0x80161168 };
            }
            0x80161168 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x801611C8 } else { 0x80161178 };
            }
            0x80161178 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80161198 } else { 0x80161188 };
            }
            0x80161188 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0x00000000;
                p.r[31] = 0x80161198;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.cycles = cyc; p.pc = 0x8015D518; return;
            }
            0x80161198 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801611AC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015CBC8; return;
            }
            0x801611AC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[31] = 0x801611B8;
                p.cycles = cyc; p.pc = 0x801619B0; return;
            }
            0x801611B8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F8));
                p.w32(p.r[16].wrapping_add(0x00000054), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004F8), p.r[2]);
                cur_pc = 0x801611C8;
            }
            0x801611C8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801611DC => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x801611F0;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80160A74; return;
            }
            0x801611F0 => {
                cyc += 2;
                p.r[31] = 0x801611F8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x801611F8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016120C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                if b_taken { p.cycles = cyc; p.pc = 0x80161284; return; }
                cur_pc = 0x80161234;
            }
            0x80161234 => {
                cyc += 3;
                p.r[19] = 0x00000001;
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017F570;
                cur_pc = 0x80161240;
            }
            0x80161240 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17]);
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80161270 } else { 0x80161250 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161250(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161250 => {
                cyc += 2;
                p.r[31] = 0x80161258;
                p.r[4] = p.r[19] << (p.r[16] & 31);
                p.cycles = cyc; p.pc = 0x801622D8; return;
            }
            0x80161258 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80161270 } else { 0x80161260 };
            }
            0x80161260 => {
                cyc += 4;
                p.r[18] = p.r[16];
                p.w32(p.r[17], p.r[19]);
                p.r[2] = p.r[18];
                cur_pc = 0x80161288;
            }
            0x80161270 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x80161240; return; }
                cur_pc = 0x80161284;
            }
            0x80161284 => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x80161288;
            }
            0x80161288 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801612A8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x80161300 } else { 0x801612C4 };
            }
            0x801612C4 => {
                cyc += 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017F570;
                cur_pc = 0x801612CC;
            }
            0x801612CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17]);
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                cur_pc = if b_taken { 0x801612EC } else { 0x801612DC };
            }
            0x801612DC => {
                cyc += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0x00000000;
                p.r[31] = 0x801612EC;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015D09C; return;
            }
            0x801612EC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801612CC } else { 0x80161300 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80161300 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161318 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004F0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0x1F800000;
                if b_taken { p.cycles = cyc; p.pc = 0x80161624; return; }
                cur_pc = 0x80161348;
            }
            0x80161348 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.r[17] = p.r[4];
                p.r[19] = 0x00000001;
                p.r[20] = 0x00000002;
                cur_pc = 0x80161358;
            }
            0x80161358 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x801614EC; return; }
                cur_pc = 0x80161360;
            }
            0x80161360 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80161498; return; }
                cur_pc = 0x80161370;
            }
            0x80161370 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000054));
                                let b_taken = p.r[2] != p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x80161498; return; }
                cur_pc = 0x80161380;
            }
            0x80161380 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x8016138C;
                p.r[4] = p.r[19] << (p.r[4] & 31);
                p.cycles = cyc; p.pc = 0x801622D8; return;
            }
            0x8016138C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801613B0 } else { 0x80161394 };
            }
            0x80161394 => {
                cyc += 2;
                p.r[31] = 0x8016139C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x8016139C => {
                cyc += 2;
                p.r[31] = 0x801613A4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8016164C; return;
            }
            0x801613A4 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.cycles = cyc; p.pc = 0x80161480; return;
            }
            0x801613B0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000052)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8016140C; return; }
                cur_pc = 0x801613C0;
            }
            0x801613C0 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80161400 } else { 0x801613E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801613e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801613E4 => {
                cyc += 2;
                p.r[31] = 0x801613EC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x801613EC => {
                cyc += 2;
                p.r[31] = 0x801613F4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8016164C; return;
            }
            0x801613F4 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                cur_pc = 0x80161480;
            }
            0x80161400 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x00000068), p.r[19]);
                cur_pc = 0x80161498;
            }
            0x8016140C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80161430 } else { 0x80161420 };
            }
            0x80161420 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                let b_taken = p.r[2] != p.r[20];
                cur_pc = if b_taken { 0x80161498 } else { 0x80161430 };
            }
            0x80161430 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                p.r[5] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 29 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80161468 } else { 0x80161448 };
            }
            0x80161448 => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F4F8;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[17]);
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x000004E8), p.r[5]);
                p.r[18] = 0x00000001;
                cur_pc = 0x80161498;
            }
            0x80161468 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80161478;
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x80161478 => {
                cyc += 2;
                p.r[31] = 0x80161480;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8016164C; return;
            }
            0x80161480 => {
                cyc += 2;
                p.r[31] = 0x80161488;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80160A74; return;
            }
            0x80161488 => {
                cyc += 2;
                p.r[31] = 0x80161490;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801608E4; return;
            }
            0x80161490 => {
                cyc += 2;
                p.r[18] = 0x00000001;
                p.r[17] = p.r[16];
                cur_pc = 0x80161498;
            }
            0x80161498 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80161358; return; }
                cur_pc = 0x801614A0;
            }
            0x801614A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != p.r[20];
                cur_pc = if b_taken { 0x801614B4 } else { 0x801614B0 };
            }
            0x801614B0 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000068), p.r[19]);
                cur_pc = 0x801614B4;
            }
            0x801614B4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x801614E0 } else { 0x801614C4 };
            }
            0x801614C4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.w32(p.r[28].wrapping_add(0x00000500), p.r[3]);
                p.w32(p.r[2], p.r[17]);
                cur_pc = 0x801614E0;
            }
            0x801614E0 => {
                cyc += 3;
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.cycles = cyc; p.pc = 0x80161358; return;
            }
            0x801614EC => {
                cyc += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[5] = 0x00000000;
                p.r[31] = 0x801614FC;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x801618C8; return;
            }
            0x801614FC => {
                cyc += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004FC));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8016157C; return; }
                cur_pc = 0x80161514;
            }
            0x80161514 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80161568; return; }
                cur_pc = 0x80161520;
            }
            0x80161520 => {
                cyc += 1;
                p.r[16] = p.r[2].wrapping_add(p.r[21]);
                cur_pc = 0x80161524;
            }
            0x80161524 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80161530;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161530(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161530 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x8016153C;
                p.cycles = cyc; p.pc = 0x8016164C; return;
            }
            0x8016153C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80161548;
                p.cycles = cyc; p.pc = 0x80160A74; return;
            }
            0x80161548 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80161554;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801608E4; return;
            }
            0x80161554 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80161524; return; }
                cur_pc = 0x80161568;
            }
            0x80161568 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                                p.w32(p.r[28].wrapping_add(0x00000500), p.r[2]);
                cur_pc = 0x8016159C;
            }
            0x8016157C => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004E8));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161594 } else { 0x80161590 };
            }
            0x80161590 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80161594;
            }
            0x80161594 => {
                cyc += 2;
                p.w32(p.r[28].wrapping_add(0x000004E4), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004E0), p.r[3]);
                cur_pc = 0x8016159C;
            }
            0x8016159C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161610 } else { 0x801615AC };
            }
            0x801615AC => {
                cyc += 5;
                p.r[17] = p.r32(p.r[28].wrapping_add(0x000004E0));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                cur_pc = if b_taken { 0x80161610 } else { 0x801615C0 };
            }
            0x801615C0 => {
                cyc += 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017F4F8;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801615CC;
            }
            0x801615CC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801615D8;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80161148; return;
            }
            0x801615D8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801615E4;
                p.cycles = cyc; p.pc = 0x8016164C; return;
            }
            0x801615E4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801615F0;
                p.cycles = cyc; p.pc = 0x80160A74; return;
            }
            0x801615F0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801615FC;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801608E4; return;
            }
            0x801615FC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801615CC } else { 0x80161610 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80161610 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E4));
                                p.w32(p.r[28].wrapping_add(0x000004E8), p.r[2]);
                p.r[31] = 0x80161624;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x80161918; return;
            }
            0x80161624 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016164C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161674 } else { 0x80161668 };
            }
            0x80161668 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000002C));
                p.r[31] = 0x80161674;
                p.cycles = cyc; p.pc = 0x8015FDA0; return;
            }
            0x80161674 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161684 => {
                cyc += 11;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[5]);
                p.r[6] = p.r[6] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[6]);
                                p.w32(p.r[5], p.r[2]);
                p.w32(p.r[6], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801616B0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6];
                p.r[2] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x80161790; return; }
                cur_pc = 0x801616E8;
            }
            0x801616E8 => {
                cyc += 5;
                p.r[6] = p.r[20].wrapping_add(p.r[21]);
                p.r[2] = p.r[6] >> 31;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[31] = 0x801616FC;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801616fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801616FC => {
                cyc += 5;
                p.r[17] = p.r[20];
                p.r[16] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80161764 } else { 0x80161710 };
            }
            0x80161710 => {
                cyc += 4;
                p.r[2] = p.r[17] << 2;
                p.r[22] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[16] << 2;
                p.r[18] = p.r[2].wrapping_add(p.r[19]);
                cur_pc = 0x80161720;
            }
            0x80161720 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[22]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000070));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000070));
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80161750 } else { 0x80161740 };
            }
            0x80161740 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[5] = p.r[17];
                p.r[31] = 0x80161750;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            0x80161750 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80161720 } else { 0x80161760 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80161760 => {
                cyc += 1;
                p.r[4] = p.r[19];
                cur_pc = 0x80161764;
            }
            0x80161764 => {
                cyc += 3;
                p.r[5] = p.r[20];
                p.r[31] = 0x80161770;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            0x80161770 => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[20];
                p.r[31] = 0x80161780;
                p.r[6] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x801616B0; return;
            }
            0x80161780 => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x80161790;
                p.r[6] = p.r[21];
                p.cycles = cyc; p.pc = 0x801616B0; return;
            }
            0x80161790 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801617BC => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6];
                p.r[2] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8016189C } else { 0x801617F4 };
            }
            0x801617F4 => {
                cyc += 5;
                p.r[6] = p.r[20].wrapping_add(p.r[21]);
                p.r[2] = p.r[6] >> 31;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[31] = 0x80161808;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            0x80161808 => {
                cyc += 5;
                p.r[17] = p.r[20];
                p.r[16] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80161870 } else { 0x8016181C };
            }
            0x8016181C => {
                cyc += 4;
                p.r[2] = p.r[17] << 2;
                p.r[22] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[16] << 2;
                p.r[18] = p.r[2].wrapping_add(p.r[19]);
                cur_pc = 0x8016182C;
            }
            0x8016182C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[22]);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8016185C } else { 0x8016184C };
            }
            0x8016184C => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[5] = p.r[17];
                p.r[31] = 0x8016185C;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            0x8016185C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8016182C } else { 0x8016186C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8016186C => {
                cyc += 1;
                p.r[4] = p.r[19];
                cur_pc = 0x80161870;
            }
            0x80161870 => {
                cyc += 3;
                p.r[5] = p.r[20];
                p.r[31] = 0x8016187C;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x80161684; return;
            }
            0x8016187C => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[20];
                p.r[31] = 0x8016188C;
                p.r[6] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x801617BC; return;
            }
            0x8016188C => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8016189C;
                p.r[6] = p.r[21];
                p.cycles = cyc; p.pc = 0x801617BC; return;
            }
            0x8016189C => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801618C8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801618EC;
                p.r[18] = p.r[6];
                p.cycles = cyc; p.pc = 0x801616B0; return;
            }
            0x801618EC => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[17];
                p.r[31] = 0x801618FC;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x801617BC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801618fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801618FC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161918 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                cur_pc = if b_taken { 0x80161960 } else { 0x8016193C };
            }
            0x8016193C => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x80161940;
            }
            0x80161940 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17]);
                p.r[31] = 0x8016194C;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80160CCC; return;
            }
            0x8016194C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80161940 } else { 0x80161960 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80161960 => {
                cyc += 2;
                p.r[31] = 0x80161968;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801612A8; return;
            }
            0x80161968 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000500));
                                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80161994 } else { 0x80161978 };
            }
            0x80161978 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w32(p.r[2].wrapping_add(0x00000068), 0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80161978 } else { 0x80161994 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80161994 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801619B0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017F570;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4], 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801619CC => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x801619FC } else { 0x801619E4 };
            }
            0x801619E4 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[31] = 0x801619F4;
                p.cycles = cyc; p.pc = 0x8015AD64; return;
            }
            0x801619F4 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                cur_pc = 0x801619FC;
            }
            0x801619FC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161A0C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[7];
                cur_pc = if b_taken { 0x80161A4C } else { 0x80161A44 };
            }
            0x80161A44 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80161C34; return;
            }
            0x80161A4C => {
                cyc += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80161A58;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x80161A58 => {
                cyc += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[16], p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.cycles = cyc; p.pc = 0x80161B18; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161b18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161B18 => {
                cyc += 71;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000008), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000009)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000A), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000B)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000B), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0x00000000;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[3] as u16);
                cur_pc = 0x80161C34;
            }
            0x80161C34 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161C48 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000017;
                p.r[31] = 0x80161C60;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80161C70; return;
            }
            0x80161C60 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80161C70 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[30] = p.r[7];
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[18] = if p.r[17] < 0x00000001 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80161CB8 } else { 0x80161CB4 };
            }
            0x80161CB4 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80161CB8;
            }
            0x80161CB8 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[23] as i32) < 24 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80161CE0 } else { 0x80161CC4 };
            }
            0x80161CC4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80161CD0 } else { 0x80161CCC };
            }
            0x80161CCC => {
                cyc += 1;
                p.r[23] = 0x00000017;
                cur_pc = 0x80161CD0;
            }
            0x80161CD0 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) < 0;
                p.r[2] = if (p.r[23] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x80161CE0 } else { 0x80161CD8 };
            }
            0x80161CD8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80161CE8 } else { 0x80161CE0 };
            }
            0x80161CE0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFD;
                p.cycles = cyc; p.pc = 0x801622A4; return;
            }
            0x80161CE8 => {
                cyc += 4;
                p.r[20] = p.r[5];
                p.r[2] = if (p.r[20] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80162240; return; }
                cur_pc = 0x80161CF8;
            }
            0x80161CF8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r[2] << (p.r[20] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80162230; return; }
                cur_pc = 0x80161D0C;
            }
            0x80161D0C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[19] = p.r[20] << 3;
                cur_pc = if b_taken { 0x80161D20 } else { 0x80161D14 };
            }
            0x80161D14 => {
                cyc += 3;
                p.r[2] = p.r[17] & 0x10;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161D38 } else { 0x80161D20 };
            }
            0x80161D20 => {
                cyc += 6;
                p.r[2] = p.r[20] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[4] as u16);
                cur_pc = 0x80161D38;
            }
            0x80161D38 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x40;
                cur_pc = if b_taken { 0x80161D48 } else { 0x80161D40 };
            }
            0x80161D40 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161D60 } else { 0x80161D48 };
            }
            0x80161D48 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[20] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017E15C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                cur_pc = 0x80161D60;
            }
            0x80161D60 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[20] << 1;
                cur_pc = if b_taken { 0x80161D74 } else { 0x80161D68 };
            }
            0x80161D68 => {
                cyc += 3;
                p.r[2] = p.r[17] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x80161DB0; return; }
                cur_pc = 0x80161D74;
            }
            0x80161D74 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017E15C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r16(p.r[1]) as u32;
                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r[5] >> 8;
                p.r[5] = p.r[5] & 0xFF;
                p.r[6] = p.r[7] >> 8;
                p.r[31] = 0x80161D9C;
                p.r[7] = p.r[7] & 0xFF;
                p.cycles = cyc; p.pc = 0x8016236C; return;
            }
            0x80161D9C => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80161DB0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161db0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161DB0 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x80;
                cur_pc = if b_taken { 0x80161DC0 } else { 0x80161DB8 };
            }
            0x80161DB8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161DCC } else { 0x80161DC0 };
            }
            0x80161DC0 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80161DCC;
                p.r[4] = p.r[19] | 0x3;
                p.cycles = cyc; p.pc = 0x80147B30; return;
            }
            0x80161DCC => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x800;
                cur_pc = if b_taken { 0x80161DE4 } else { 0x80161DD4 };
            }
            0x80161DD4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x100;
                cur_pc = if b_taken { 0x80161E4C } else { 0x80161DDC };
            }
            0x80161DDC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161E08 } else { 0x80161DE4 };
            }
            0x80161DE4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x80161E04 } else { 0x80161DF4 };
            }
            0x80161DF4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161E08 } else { 0x80161DFC };
            }
            0x80161DFC => {
                cyc += 2;
                p.r[5] = 0x00000080;
                cur_pc = 0x80161E08;
            }
            0x80161E04 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80161E08;
            }
            0x80161E08 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000007F;
                cur_pc = if b_taken { 0x80161E20 } else { 0x80161E1C };
            }
            0x80161E1C => {
                cyc += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                cur_pc = 0x80161E20;
            }
            0x80161E20 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[2] << 8;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                cur_pc = 0x80161E4C;
            }
            0x80161E4C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x1000;
                cur_pc = if b_taken { 0x80161E5C } else { 0x80161E54 };
            }
            0x80161E54 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161E9C } else { 0x80161E5C };
            }
            0x80161E5C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000000F;
                cur_pc = if b_taken { 0x80161E74 } else { 0x80161E70 };
            }
            0x80161E70 => {
                cyc += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                cur_pc = 0x80161E74;
            }
            0x80161E74 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[4] = p.r[2] & 0xFF0F;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                cur_pc = 0x80161E9C;
            }
            0x80161E9C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x8000;
                cur_pc = if b_taken { 0x80161EAC } else { 0x80161EA4 };
            }
            0x80161EA4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80161EE8 } else { 0x80161EAC };
            }
            0x80161EAC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000000F;
                cur_pc = if b_taken { 0x80161EC4 } else { 0x80161EC0 };
            }
            0x80161EC0 => {
                cyc += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                cur_pc = 0x80161EC4;
            }
            0x80161EC4 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] & 0xFFF0;
                p.r[2] = p.r[6] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                cur_pc = 0x80161EE8;
            }
            0x80161EE8 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x2000;
                p.cycles = cyc; p.pc = if b_taken { 0x80161F00 } else { 0x80161EF0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161ef0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80161EF0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x200;
                cur_pc = if b_taken { 0x80161F94 } else { 0x80161EF8 };
            }
            0x80161EF8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161F50 } else { 0x80161F00 };
            }
            0x80161F00 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80161F4C } else { 0x80161F10 };
            }
            0x80161F10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80161F28 } else { 0x80161F18 };
            }
            0x80161F18 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161F50 } else { 0x80161F20 };
            }
            0x80161F20 => {
                cyc += 2;
                p.r[5] = 0x00000100;
                cur_pc = 0x80161F50;
            }
            0x80161F28 => {
                cyc += 3;
                p.r[2] = 0x00000005;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x80161F44 } else { 0x80161F34 };
            }
            0x80161F34 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = 0x00000300;
                cur_pc = if b_taken { 0x80161F50 } else { 0x80161F3C };
            }
            0x80161F3C => {
                cyc += 2;
                p.r[5] = 0x00000100;
                cur_pc = 0x80161F50;
            }
            0x80161F44 => {
                cyc += 2;
                p.r[5] = 0x00000200;
                cur_pc = 0x80161F50;
            }
            0x80161F4C => {
                cyc += 1;
                p.r[5] = 0x00000100;
                cur_pc = 0x80161F50;
            }
            0x80161F50 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000007F;
                cur_pc = if b_taken { 0x80161F68 } else { 0x80161F64 };
            }
            0x80161F64 => {
                cyc += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                cur_pc = 0x80161F68;
            }
            0x80161F68 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[4] = p.r[2] & 0x3F;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x80161F94;
            }
            0x80161F94 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x4000;
                cur_pc = if b_taken { 0x80161FAC } else { 0x80161F9C };
            }
            0x80161F9C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x400;
                if b_taken { p.cycles = cyc; p.pc = 0x80162010; return; }
                cur_pc = 0x80161FA4;
            }
            0x80161FA4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161FD0 } else { 0x80161FAC };
            }
            0x80161FAC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x80161FCC } else { 0x80161FBC };
            }
            0x80161FBC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80161FD0 } else { 0x80161FC4 };
            }
            0x80161FC4 => {
                cyc += 2;
                p.r[5] = 0x00000020;
                cur_pc = 0x80161FD0;
            }
            0x80161FCC => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80161FD0;
            }
            0x80161FD0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000036)) as u32;
                                p.r[2] = if p.r[2] < 0x00000020 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000001F;
                cur_pc = if b_taken { 0x80161FE8 } else { 0x80161FE4 };
            }
            0x80161FE4 => {
                cyc += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000036)) as u32;
                cur_pc = 0x80161FE8;
            }
            0x80161FE8 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[4] = p.r[2] & 0xFFC0;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80162010; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

