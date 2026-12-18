// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80138FAC {
        if v_pc < 0x80138834 {
            if v_pc >= 0x8013804C && v_pc <= 0x80138274 { f_8013804c(p); return; }
            if v_pc >= 0x8013827C && v_pc <= 0x80138468 { f_8013827c(p); return; }
            if v_pc >= 0x80138478 && v_pc <= 0x80138680 { f_80138478(p); return; }
            if v_pc >= 0x80138694 && v_pc <= 0x80138820 { f_80138694(p); return; }
        } else {
            if v_pc >= 0x80138834 && v_pc <= 0x801389F8 { f_80138834(p); return; }
            if v_pc >= 0x80138A10 && v_pc <= 0x80138B68 { f_80138a10(p); return; }
            if v_pc >= 0x80138B74 && v_pc <= 0x80138CAC { f_80138b74(p); return; }
            if v_pc >= 0x80138CC0 && v_pc <= 0x80138E14 { f_80138cc0(p); return; }
            if v_pc >= 0x80138E1C && v_pc <= 0x80138FA0 { f_80138e1c(p); return; }
        }
    } else {
        if v_pc < 0x80139588 {
            if v_pc >= 0x80138FAC && v_pc <= 0x80139178 { f_80138fac(p); return; }
            if v_pc >= 0x80139180 && v_pc <= 0x80139274 { f_80139180(p); return; }
            if v_pc >= 0x80139280 && v_pc <= 0x801393D8 { f_80139280(p); return; }
            if v_pc >= 0x801393F8 && v_pc <= 0x80139570 { f_801393f8(p); return; }
        } else {
            if v_pc >= 0x80139588 && v_pc <= 0x801396FC { f_80139588(p); return; }
            if v_pc >= 0x80139708 && v_pc <= 0x80139A10 { f_80139708(p); return; }
            if v_pc >= 0x80139A18 && v_pc <= 0x80139CF4 { f_80139a18(p); return; }
            if v_pc >= 0x80139CF8 && v_pc <= 0x80139E6C { f_80139cf8(p); return; }
            if v_pc >= 0x80139E74 && v_pc <= 0x80139FD4 { f_80139e74(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8013804c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013804C => {
                cyc += 1;
                p.r[2] = 0x00000018;
                cur_pc = 0x80138050;
            }
            0x80138050 => {
                cyc += 6;
                p.w16(p.r[12].wrapping_add(0x00000024), p.r[6] as u16);
                p.w16(p.r[12].wrapping_add(0x00000026), p.r[7] as u16);
                p.w16(p.r[12].wrapping_add(0x00000028), p.r[2] as u16);
                p.w16(p.r[12].wrapping_add(0x0000002A), p.r[13] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138068 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80138088;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80139498; return;
            }
            0x80138088 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006E0), 0u32);
                p.r[31] = 0x80138094;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801396C8; return;
            }
            0x80138094 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006E4));
                p.r[31] = 0x801380A0;
                p.r[5] = 0x00000020;
                p.cycles = cyc; p.pc = 0x8013A540; return;
            }
            0x801380A0 => {
                cyc += 6;
                p.r[4] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[5] = 0x00000001;
                p.r[6] = 0xFFFFFFFF;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801380B8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8013DB10; return;
            }
            0x801380B8 => {
                cyc += 2;
                p.r[31] = 0x801380C0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80138478; return;
            }
            0x801380C0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801380D8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80138110 } else { 0x801380EC };
            }
            0x801380EC => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE22];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80138110 } else { 0x80138100 };
            }
            0x80138100 => {
                cyc += 2;
                p.r[31] = 0x80138108;
                p.cycles = cyc; p.pc = 0x8013DD78; return;
            }
            0x80138108 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE22, 0u32);
                cur_pc = 0x80138110;
            }
            0x80138110 => {
                cyc += 6;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64531];
                p.r[16] = 0x80190000;
                p.r[16] = 0x801914DC;
                p.r[31] = 0x80138128;
                p.r[4] = 0x801914DC;
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80138128 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64538] & 0xFFFF;
                p.r[6] = 0x80190000;
                p.r[6] = p.ram[0x64536];
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[4] = p.r[6] << 3;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000014C8)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000014CC)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[5] << 16;
                cur_pc = if b_taken { 0x801381AC } else { 0x80138178 };
            }
            0x80138178 => {
                cyc += 11;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x64538] >> 16) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64531];
                p.r[5] = p.lo;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x801381A4;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80139644; return;
            }
            0x801381A4 => {
                cyc += 2;
                cur_pc = 0x801381F0;
            }
            0x801381AC => {
                cyc += 17;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64539, p.r[2]);
                p.r[2] = if p.r[6] < 0x00000001 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w32_ram(0x64536, p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000014C8)) as u32;
                                p.w16(p.r[16], p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000014CA)) as u32;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64537, 16, p.r[2] as u16);
                cur_pc = 0x801381F0;
            }
            0x801381F0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138204 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00800000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r[16];
                cur_pc = 0x8013822C;
            }
            0x8013822C => {
                cyc += 2;
                p.r[31] = 0x80138234;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x801382A8; return;
            }
            0x80138234 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = p.r[17] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x8013827C; return; }
                cur_pc = 0x80138240;
            }
            0x80138240 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[2]);
                p.r[31] = 0x8013826C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80139B9C; return;
            }
            0x8013826C => {
                cyc += 2;
                p.r[31] = 0x80138274;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013DB98; return;
            }
            0x80138274 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80138288; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013827c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013827C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x8013822C; return; }
                cur_pc = 0x80138284;
            }
            0x80138284 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80138288;
            }
            0x80138288 => {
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
            0x801382A8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00800000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = 0x801382CC;
            }
            0x801382CC => {
                cyc += 2;
                p.r[31] = 0x801382D4;
                p.r[5] = p.r[29].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x8013DC94; return;
            }
            0x801382D4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x801382EC } else { 0x801382DC };
            }
            0x801382DC => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801382CC } else { 0x801382E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801382E4 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x801383B0;
            }
            0x801382EC => {
                cyc += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if p.r[2] < p.r[18] { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x0000034C), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80138314 } else { 0x80138310 };
            }
            0x80138310 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000006E0), p.r[2]);
                cur_pc = 0x80138314;
            }
            0x80138314 => {
                cyc += 5;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000350));
                                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8013833C } else { 0x80138328 };
            }
            0x80138328 => {
                cyc += 5;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000354));
                                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8013834C } else { 0x8013833C };
            }
            0x8013833C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                p.w32(p.r[28].wrapping_add(0x00000350), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000354), p.r[3]);
                cur_pc = 0x8013834C;
            }
            0x8013834C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013837C } else { 0x8013835C };
            }
            0x8013835C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000350));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x80138380;
            }
            0x8013837C => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000350));
                cur_pc = 0x80138380;
            }
            0x80138380 => {
                cyc += 12;
                                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000354));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w16(p.r[17].wrapping_add(0x0000001E), p.r[4] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000016), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[4] as u16);
                cur_pc = 0x801383B0;
            }
            0x801383B0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801383CC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = 0x00800000;
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80138468 } else { 0x801383E8 };
            }
            0x801383E8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x801383EC;
            }
            0x801383EC => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80138458 } else { 0x8013840C };
            }
            0x8013840C => {
                cyc += 19;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000026), p.r[2] as u16);
                cur_pc = 0x80138458;
            }
            0x80138458 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801383EC } else { 0x80138468 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138468 => {
                cyc += 4;
                p.w32(p.r[4].wrapping_add(0x0000002C), 0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138478(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138478 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = 0x00000015;
                cur_pc = 0x8013848C;
            }
            0x8013848C => {
                cyc += 3;
                p.r[5] = p.r[16];
                p.r[31] = 0x80138498;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x80138498 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000015;
                cur_pc = if b_taken { 0x8013848C } else { 0x801384A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801384A0 => {
                cyc += 2;
                p.r[31] = 0x801384A8;
                p.r[4] = 0x000001C0;
                p.cycles = cyc; p.pc = 0x8013D9B4; return;
            }
            0x801384A8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801384A0 } else { 0x801384B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801384B0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801384C4 => {
                cyc += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.r[22] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[7] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w8(p.r[28].wrapping_add(0x000006D8), p.r[7] as u8);
                let b_taken = p.r[17] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[6] as u8);
                cur_pc = if b_taken { 0x80138520 } else { 0x8013851C };
            }
            0x8013851C => {
                cyc += 1;
                p.r[22] = 0x00000003;
                cur_pc = 0x80138520;
            }
            0x80138520 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8013852C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013CF8C; return;
            }
            0x8013852C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8013853C } else { 0x80138534 };
            }
            0x80138534 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80138750; return;
            }
            0x8013853C => {
                cyc += 9;
                p.r[5] = 0x00000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60356];
                p.r[6] = 0x00000001;
                p.r[16] = 0x80190000;
                p.r[16] = 0x801914B8;
                p.w32(p.r[28].wrapping_add(0x000006E4), p.r[2]);
                p.r[31] = 0x80138560;
                p.r[19] = p.r[17];
                p.cycles = cyc; p.pc = 0x80145EF8; return;
            }
            0x80138560 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x0000007F;
                p.r[31] = 0x80138570;
                p.r[6] = 0x0000007F;
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x80138570 => {
                cyc += 23;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000021)) as u32;
                p.r[4] = p.r8(p.r[29].wrapping_add(0x00000022)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.w8(p.r[28].wrapping_add(0x000006DC), p.r[2] as u8);
                p.w8(p.r[28].wrapping_add(0x000006DD), p.r[3] as u8);
                p.w8(p.r[28].wrapping_add(0x000006DE), p.r[4] as u8);
                p.r[5] = p.r8(p.r[8]) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000084));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000008C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[4] = p.r[16];
                p.r[31] = 0x801385CC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[8]);
                p.cycles = cyc; p.pc = 0x80137FD0; return;
            }
            0x801385CC => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801810B0;
                p.r[5] = 0x80140000;
                p.r[5] = 0x801380D8;
                p.r[31] = 0x801385E4;
                p.cycles = cyc; p.pc = 0x80138068; return;
            }
            0x801385E4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801385F0;
                p.r[5] = p.r[21];
                p.cycles = cyc; p.pc = 0x80138204; return;
            }
            0x801385F0 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80138718; return; }
                cur_pc = 0x801385F8;
            }
            0x801385F8 => {
                cyc += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x64530];
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x80138618;
                p.r[5] = p.r[22];
                p.cycles = cyc; p.pc = 0x801395C8; return;
            }
            0x80138618 => {
                cyc += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000028)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000002A)) as i16 as i32) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.lo;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x80138640;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80139644; return;
            }
            0x80138640 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013864C;
                p.r[5] = p.r[21];
                p.cycles = cyc; p.pc = 0x80138204; return;
            }
            0x8013864C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80138658;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801383CC; return;
            }
            0x80138658 => {
                cyc += 2;
                p.r[31] = 0x80138660;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80138660 => {
                cyc += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x64536];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[5] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[17] = p.r[5];
                p.w8(p.r[8], p.r[5] as u8);
                let b_taken = p.r[19] == 0u32;
                p.r[2] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80138694; return; }
                cur_pc = 0x80138680;
            }
            0x80138680 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.w8(p.r[2].wrapping_add(0x00000011), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x80138694; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138694(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138694 => {
                cyc += 5;
                p.r[4] = p.r[5] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = p.r[4] << 2;
                p.r[31] = 0x801386A8;
                p.r[4] = p.r[30].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x801386A8 => {
                cyc += 2;
                p.r[31] = 0x801386B0;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80141430; return;
            }
            0x801386B0 => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                cur_pc = if b_taken { 0x801386C0 } else { 0x801386B8 };
            }
            0x801386B8 => {
                cyc += 2;
                p.r[31] = 0x801386C0;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80144258; return;
            }
            0x801386C0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000006E0));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801386F0 } else { 0x801386D0 };
            }
            0x801386D0 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801385F0; return; }
                cur_pc = 0x801386D8;
            }
            0x801386D8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000034C));
                p.r[5] = p.r[21];
                let j_tgt = p.r[20];
                p.r[31] = 0x801386E8;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801386E8 => {
                cyc += 2;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x801385F0; return;
            }
            0x801386F0 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x80138718 } else { 0x801386F8 };
            }
            0x801386F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006E0));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80138718 } else { 0x80138708 };
            }
            0x80138708 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x80138720 } else { 0x80138718 };
            }
            0x80138718 => {
                cyc += 2;
                p.r[23] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x80138720;
            }
            0x80138720 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80138570; return; }
                cur_pc = 0x80138728;
            }
            0x80138728 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[31] = 0x80138734;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x80138734 => {
                cyc += 2;
                p.r[31] = 0x8013873C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801396C8; return;
            }
            0x8013873C => {
                cyc += 2;
                p.r[31] = 0x80138744;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013AB4C; return;
            }
            0x80138744 => {
                cyc += 2;
                p.r[31] = 0x8013874C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            0x8013874C => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x80138750;
            }
            0x80138750 => {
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
            0x80138784 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013878C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180EE4;
                p.r[3] = 0x80200000;
                p.r[3] = 0x801FAD48;
                cur_pc = 0x8013879C;
            }
            0x8013879C => {
                cyc += 5;
                p.w32(p.r[2], 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.r[1] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                cur_pc = if b_taken { 0x8013879C } else { 0x801387B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801387B0 => {
                cyc += 28;
                p.r[2] = 0x00000004;
                                                                                p.r[4] = 0x80140000;
                p.r[4] = 0x80138838;
                p.r[4] = 0x8013883C;
                p.r[2] = p.ram[0x4E20F];
                p.r[8] = 0x80000000;
                p.r[29] = p.r[2] | p.r[8];
                p.r[4] = 0x80200000;
                p.r[4] = 0x801FAD48;
                p.r[4] = 0x00FD6A40;
                p.r[4] = 0x001FAD48;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F833];
                                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.r[4] = 0x801FAD48;
                p.r[1] = 0x80180000;
                p.w32_ram(0x6042F, p.r[31]);
                p.r[28] = 0x80180000;
                p.r[28] = 0x801809D4;
                p.r[30] = p.r[29];
                p.r[31] = 0x80138820;
                p.r[4] = 0x801FAD4C;
                p.cycles = cyc; p.pc = 0x80145E10; return;
            }
            0x80138820 => {
                cyc += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.ram[0x6042F];
                                p.r[31] = 0x80138834;
                p.cycles = cyc; p.pc = 0x8012C8DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138834(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138834 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80138834); return;
            }
            0x80138838 => {
                cyc += 4;
                                                                                cur_pc = 0x80138848;
            }
            0x80138848 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000038;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138858 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000000E;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138868 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000019;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138878 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000002A;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138888 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000002F;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80138898 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000030;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801388A8 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000003F;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801388B8 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFD80);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000280), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000288), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x0000028C), p.r[7]);
                p.r[8] = p.r[5];
                p.r[2] = (p.r8(p.r[8]) as i8 as i32) as u32;
                p.r[10] = 0x00000000;
                let b_taken = p.r[2] == 0u32;
                p.r[12] = p.r[29].wrapping_add(0x00000288);
                if b_taken { p.cycles = cyc; p.pc = 0x801393D4; return; }
                cur_pc = 0x801388E0;
            }
            0x801388E0 => {
                cyc += 22;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[30]);
                p.r[30] = 0x00000064;
                p.r[23] = 0x0000006E;
                p.r[22] = 0xFFFFFFFB;
                p.r[21] = 0x00000023;
                p.r[20] = 0xFFFFFFFD;
                p.r[19] = 0x0000002B;
                p.r[18] = 0x0000002D;
                p.r[17] = 0xFFFFFFBF;
                p.r[16] = 0xFFFFFFF7;
                p.r[11] = 0x00000030;
                p.r[13] = 0x00000020;
                p.r[31] = 0xFFFFFFFE;
                p.r[1] = 0x00000025;
                cur_pc = 0x80138938;
            }
            0x80138938 => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                cur_pc = if b_taken { 0x8013894C } else { 0x80138940 };
            }
            0x80138940 => {
                cyc += 3;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[14].wrapping_add(p.r[10]);
                if b_taken { p.cycles = cyc; p.pc = 0x801391EC; return; }
                cur_pc = 0x8013894C;
            }
            0x8013894C => {
                cyc += 11;
                p.r[24] = 0x80160000;
                p.r[24] = 0x8016496C;
                p.r[1] = p.ram[0x5925B];
                p.r[15] = p.r[29].wrapping_add(0x00000054);
                p.w32(p.r[15], p.r[1]);
                p.r[25] = p.ram[0x5925C];
                p.r[7] = p.r[29].wrapping_add(0x00000268);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[25]);
                p.r[1] = p.ram[0x5925D];
                                p.w32(p.r[15].wrapping_add(0x00000008), p.r[1]);
                cur_pc = 0x80138978;
            }
            0x80138978 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                let b_taken = p.r[2] != p.r[18];
                cur_pc = if b_taken { 0x801389A0 } else { 0x80138988 };
            }
            0x80138988 => {
                cyc += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[14] & p.r[31];
                p.r[24] = p.r[15] | 0x1;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[24]);
                cur_pc = if b_taken { 0x80138978 } else { 0x801389A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801389A0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x801389C0 } else { 0x801389A8 };
            }
            0x801389A8 => {
                cyc += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[25] & p.r[20];
                p.r[15] = p.r[14] | 0x2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[15]);
                cur_pc = if b_taken { 0x80138978 } else { 0x801389C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801389C0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[13];
                cur_pc = if b_taken { 0x801389D0 } else { 0x801389C8 };
            }
            0x801389C8 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[13] as u8);
                cur_pc = if b_taken { 0x80138978 } else { 0x801389D0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801389D0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[21];
                cur_pc = if b_taken { 0x801389F0 } else { 0x801389D8 };
            }
            0x801389D8 => {
                cyc += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & p.r[22];
                p.r[14] = p.r[25] | 0x4;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                cur_pc = if b_taken { 0x80138978 } else { 0x801389F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801389F0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[11];
                p.r[1] = 0x0000002A;
                if b_taken { p.cycles = cyc; p.pc = 0x80138A14; return; }
                cur_pc = 0x801389F8;
            }
            0x801389F8 => {
                cyc += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] & p.r[16];
                p.r[25] = p.r[24] | 0x8;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                if !b_taken { p.cycles = cyc; p.pc = 0x80138A10; return; }
                cur_pc = 0x80138978;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138a10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138A10 => {
                cyc += 1;
                p.r[1] = 0x0000002A;
                cur_pc = 0x80138A14;
            }
            0x80138A14 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80138A64 } else { 0x80138A1C };
            }
            0x80138A1C => {
                cyc += 7;
                p.r[14] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[14]);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                                let b_taken = (p.r[15] as i32) >= 0;
                cur_pc = if b_taken { 0x80138A54 } else { 0x80138A38 };
            }
            0x80138A38 => {
                cyc += 7;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & p.r[31];
                p.r[14] = p.r[25] | 0x1;
                p.r[24] = 0u32.wrapping_sub(p.r[15]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[24]);
                cur_pc = 0x80138A54;
            }
            0x80138A54 => {
                cyc += 3;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80138AAC } else { 0x80138A60 };
            }
            0x80138A60 => {
                cyc += 1;
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                cur_pc = 0x80138A64;
            }
            0x80138A64 => {
                cyc += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80138AAC } else { 0x80138A6C };
            }
            0x80138A6C => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x0000002E;
                cur_pc = if b_taken { 0x80138AB0 } else { 0x80138A74 };
            }
            0x80138A74 => {
                cyc += 13;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[14] = p.r[25] << 2;
                p.r[14] = p.r[14].wrapping_add(p.r[25]);
                p.r[14] = p.r[14] << 1;
                p.r[15] = p.r[14].wrapping_add(p.r[2]);
                p.r[24] = p.r[15].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[24]);
                p.r[2] = (p.r8(p.r[8]) as i8 as i32) as u32;
                                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80138AAC } else { 0x80138AA8 };
            }
            0x80138AA8 => {
                cyc += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[1] = 0x0000002E;
                cur_pc = if b_taken { 0x80138A74 } else { 0x80138AB0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138AAC => {
                cyc += 1;
                p.r[1] = 0x0000002E;
                cur_pc = 0x80138AB0;
            }
            0x80138AB0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138B58 } else { 0x80138AB8 };
            }
            0x80138AB8 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[1] = 0x0000002A;
                let b_taken = p.r[2] != p.r[1];
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80138AE0 } else { 0x80138AC8 };
            }
            0x80138AC8 => {
                cyc += 6;
                p.r[25] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80138B30 } else { 0x80138AE0 };
            }
            0x80138AE0 => {
                cyc += 3;
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80138B30 } else { 0x80138AEC };
            }
            0x80138AEC => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138B34 } else { 0x80138AF4 };
            }
            0x80138AF4 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138AF8;
            }
            0x80138AF8 => {
                cyc += 12;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[15] = p.r[14] << 2;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15] << 1;
                p.r[24] = p.r[15].wrapping_add(p.r[2]);
                p.r[25] = p.r[24].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                p.r[2] = (p.r8(p.r[8]) as i8 as i32) as u32;
                                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80138B30 } else { 0x80138B28 };
            }
            0x80138B28 => {
                cyc += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138AF8 } else { 0x80138B30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138B30 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138B34;
            }
            0x80138B34 => {
                cyc += 3;
                                let b_taken = (p.r[14] as i32) < 0;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138B58 } else { 0x80138B40 };
            }
            0x80138B40 => {
                cyc += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0xFFFFFFEF;
                p.r[24] = p.r[15] & p.r[1];
                p.r[25] = p.r[24] | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138B58;
            }
            0x80138B58 => {
                cyc += 4;
                                p.r[15] = p.r[14] & 0x1;
                let b_taken = p.r[15] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801391FC; return; }
                cur_pc = 0x80138B68;
            }
            0x80138B68 => {
                cyc += 3;
                p.r[24] = p.r[14] & p.r[16];
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[24]);
                p.cycles = cyc; p.pc = if b_taken { 0x801391FC } else { 0x80138B74 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138b74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138B74 => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138B78;
            }
            0x80138B78 => {
                cyc += 7;
                p.r[1] = 0xFFFFFFDF;
                p.r[15] = p.r[25] & p.r[1];
                p.r[14] = p.r[15] | 0x20;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x801391FC; return; }
                cur_pc = 0x80138B94;
            }
            0x80138B94 => {
                cyc += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138B98;
            }
            0x80138B98 => {
                cyc += 7;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[25] = p.r[24] & p.r[17];
                p.r[15] = p.r[25] | 0x40;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[15]);
                p.r[2] = (p.r8(p.r[8]) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801391FC; return; }
                cur_pc = 0x80138BB4;
            }
            0x80138BB4 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138BB8;
            }
            0x80138BB8 => {
                cyc += 7;
                p.r[1] = 0xFFFFFF7F;
                p.r[24] = p.r[14] & p.r[1];
                p.r[25] = p.r[24] | 0x80;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x801391FC; return; }
                cur_pc = 0x80138BD4;
            }
            0x80138BD4 => {
                cyc += 7;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[24] = p.r[14] << 25;
                p.r[25] = p.r[24] >> 31;
                p.r[6] = 0x00000000;
                let b_taken = p.r[25] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                cur_pc = if b_taken { 0x80138BFC } else { 0x80138BF0 };
            }
            0x80138BF0 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80138C04 } else { 0x80138BFC };
            }
            0x80138BFC => {
                cyc += 2;
                p.r[3] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = 0x80138C04;
            }
            0x80138C04 => {
                cyc += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[15] << 26;
                p.r[24] = p.r[14] >> 31;
                let b_taken = p.r[24] == 0u32;
                cur_pc = if b_taken { 0x80138C24 } else { 0x80138C1C };
            }
            0x80138C1C => {
                cyc += 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = 0x80138C24;
            }
            0x80138C24 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138C3C } else { 0x80138C2C };
            }
            0x80138C2C => {
                cyc += 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[18] as u8);
                cur_pc = if b_taken { 0x80138CA8 } else { 0x80138C38 };
            }
            0x80138C38 => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138C3C;
            }
            0x80138C3C => {
                cyc += 5;
                                p.r[15] = p.r[25] << 30;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138CAC } else { 0x80138C50 };
            }
            0x80138C50 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[19] as u8);
                cur_pc = if b_taken { 0x80138CA8 } else { 0x80138C58 };
            }
            0x80138C58 => {
                cyc += 7;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[15] = p.r[25] << 25;
                p.r[14] = p.r[15] >> 31;
                p.r[6] = 0x00000000;
                let b_taken = p.r[14] == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                cur_pc = if b_taken { 0x80138C80 } else { 0x80138C74 };
            }
            0x80138C74 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80138C88 } else { 0x80138C80 };
            }
            0x80138C80 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = 0x80138C88;
            }
            0x80138C88 => {
                cyc += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] << 26;
                p.r[15] = p.r[25] >> 31;
                let b_taken = p.r[15] == 0u32;
                cur_pc = if b_taken { 0x80138CA4 } else { 0x80138CA0 };
            }
            0x80138CA0 => {
                cyc += 1;
                p.r[3] = p.r[3] & 0xFFFF;
                cur_pc = 0x80138CA4;
            }
            0x80138CA4 => {
                cyc += 1;
                p.w8(p.r[29].wrapping_add(0x00000055), 0u32 as u8);
                cur_pc = 0x80138CA8;
            }
            0x80138CA8 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138CAC;
            }
            0x80138CAC => {
                cyc += 5;
                                p.r[24] = p.r[14] << 27;
                p.r[25] = p.r[24] >> 31;
                let b_taken = p.r[25] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80138D04 } else { 0x80138CC0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138cc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138CC0 => {
                cyc += 4;
                p.r[15] = p.r[14] << 28;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138CF0 } else { 0x80138CD0 };
            }
            0x80138CD0 => {
                cyc += 5;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[14] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                let b_taken = p.r[14] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138CF0 } else { 0x80138CE4 };
            }
            0x80138CE4 => {
                cyc += 3;
                p.r[15] = p.r[25].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[15]);
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138CF0;
            }
            0x80138CF0 => {
                cyc += 3;
                                let b_taken = (p.r[24] as i32) > 0;
                cur_pc = if b_taken { 0x80138D04 } else { 0x80138CFC };
            }
            0x80138CFC => {
                cyc += 2;
                p.r[14] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                cur_pc = 0x80138D04;
            }
            0x80138D04 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[1] = 0x0000000A;
                cur_pc = if b_taken { 0x80138D30 } else { 0x80138D0C };
            }
            0x80138D0C => {
                cyc += 9;
                p.op_divu(p.r[3], p.r[1]);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[25] = p.hi;
                p.r[15] = p.r[25].wrapping_add(0x00000030);
                p.r[3] = p.lo;
                p.w8(p.r[7], p.r[15] as u8);
                let b_taken = p.r[3] != 0u32;
                p.r[1] = 0x0000000A;
                cur_pc = if b_taken { 0x80138D0C } else { 0x80138D30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138D30 => {
                cyc += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[1] = if (p.r[6] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[25] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                cur_pc = if b_taken { 0x80138D60 } else { 0x80138D44 };
            }
            0x80138D44 => {
                cyc += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80138D44 } else { 0x80138D5C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138D5C => {
                cyc += 1;
                p.r[25] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                cur_pc = 0x80138D60;
            }
            0x80138D60 => {
                cyc += 3;
                                let b_taken = p.r[25] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x80138D6C;
            }
            0x80138D6C => {
                cyc += 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7], p.r[25] as u8);
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x80138D7C;
            }
            0x80138D7C => {
                cyc += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138D80;
            }
            0x80138D80 => {
                cyc += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[14] = p.r[24] << 25;
                p.r[25] = p.r[14] >> 31;
                p.r[6] = 0x00000000;
                let b_taken = p.r[25] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                cur_pc = if b_taken { 0x80138DA4 } else { 0x80138D98 };
            }
            0x80138D98 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80138DAC } else { 0x80138DA4 };
            }
            0x80138DA4 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = 0x80138DAC;
            }
            0x80138DAC => {
                cyc += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] << 26;
                p.r[14] = p.r[24] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138DCC } else { 0x80138DC4 };
            }
            0x80138DC4 => {
                cyc += 2;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138DCC;
            }
            0x80138DCC => {
                cyc += 5;
                                p.r[15] = p.r[25] << 27;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] != 0u32;
                cur_pc = if b_taken { 0x80138E14 } else { 0x80138DE0 };
            }
            0x80138DE0 => {
                cyc += 4;
                p.r[14] = p.r[25] << 28;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138E00 } else { 0x80138DF0 };
            }
            0x80138DF0 => {
                cyc += 4;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000058));
                                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[24]);
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138E00;
            }
            0x80138E00 => {
                cyc += 3;
                                let b_taken = (p.r[25] as i32) > 0;
                cur_pc = if b_taken { 0x80138E14 } else { 0x80138E0C };
            }
            0x80138E0C => {
                cyc += 2;
                p.r[14] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                cur_pc = 0x80138E14;
            }
            0x80138E14 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.cycles = cyc; p.pc = if b_taken { 0x80138E3C } else { 0x80138E1C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138e1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138E1C => {
                cyc += 7;
                p.r[15] = p.r[3] & 0x7;
                p.r[24] = p.r[15].wrapping_add(0x00000030);
                p.r[3] = p.r[3] >> 3;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[24] as u8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80138E1C } else { 0x80138E38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138E38 => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138E3C;
            }
            0x80138E3C => {
                cyc += 5;
                                p.r[14] = p.r[25] << 29;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138E78 } else { 0x80138E50 };
            }
            0x80138E50 => {
                cyc += 2;
                let b_taken = p.r[6] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138E78 } else { 0x80138E58 };
            }
            0x80138E58 => {
                cyc += 4;
                p.r[24] = (p.r8(p.r[7]) as i8 as i32) as u32;
                                let b_taken = p.r[11] == p.r[24];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138E78 } else { 0x80138E68 };
            }
            0x80138E68 => {
                cyc += 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7], p.r[11] as u8);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138E78;
            }
            0x80138E78 => {
                cyc += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[25] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x80138E88;
            }
            0x80138E88 => {
                cyc += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80138E88 } else { 0x80138EA0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138EA0 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x80138EA8;
            }
            0x80138EA8 => {
                cyc += 15;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] & p.r[17];
                p.r[25] = p.r[24] | 0x40;
                p.r[14] = p.r[25] << 25;
                p.r[15] = p.r[14] >> 31;
                p.r[24] = p.r[25] >> 4;
                p.r[14] = p.r[15] ^ p.r[24];
                p.r[15] = p.r[14] << 31;
                p.r[24] = p.r[15] >> 27;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[14] = p.r[24] ^ p.r[25];
                p.r[15] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[15]);
                cur_pc = 0x80138EE4;
            }
            0x80138EE4 => {
                cyc += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[4] = 0x80160000;
                p.r[4] = 0x80164978;
                p.r[6] = 0x00000000;
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                cur_pc = if b_taken { 0x80138F10 } else { 0x80138EFC };
            }
            0x80138EFC => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                cur_pc = 0x80138F00;
            }
            0x80138F00 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016498C;
                p.r[6] = 0x00000000;
                p.r[9] = p.r[25].wrapping_add(p.r[10]);
                cur_pc = 0x80138F10;
            }
            0x80138F10 => {
                cyc += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[14] << 25;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] == 0u32;
                cur_pc = if b_taken { 0x80138F34 } else { 0x80138F28 };
            }
            0x80138F28 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80138F3C } else { 0x80138F34 };
            }
            0x80138F34 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[12]);
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                cur_pc = 0x80138F3C;
            }
            0x80138F3C => {
                cyc += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[25] << 26;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x80138F5C } else { 0x80138F54 };
            }
            0x80138F54 => {
                cyc += 2;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x80138F5C;
            }
            0x80138F5C => {
                cyc += 5;
                                p.r[25] = p.r[24] << 27;
                p.r[14] = p.r[25] >> 31;
                let b_taken = p.r[14] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80138FB4; return; }
                cur_pc = 0x80138F70;
            }
            0x80138F70 => {
                cyc += 4;
                p.r[15] = p.r[24] << 28;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138FA0 } else { 0x80138F80 };
            }
            0x80138F80 => {
                cyc += 5;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[15] = p.r[24] << 29;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                cur_pc = if b_taken { 0x80138F9C } else { 0x80138F94 };
            }
            0x80138F94 => {
                cyc += 2;
                p.r[24] = p.r[14].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[24]);
                cur_pc = 0x80138F9C;
            }
            0x80138F9C => {
                cyc += 1;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138FA0;
            }
            0x80138FA0 => {
                cyc += 3;
                                let b_taken = (p.r[15] as i32) > 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80138FB4 } else { 0x80138FAC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138fac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80138FAC => {
                cyc += 2;
                p.r[25] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                cur_pc = 0x80138FB4;
            }
            0x80138FB4 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = if b_taken { 0x80138FE0 } else { 0x80138FBC };
            }
            0x80138FBC => {
                cyc += 8;
                p.r[14] = p.r[3] & 0xF;
                p.r[24] = p.r[4].wrapping_add(p.r[14]);
                p.r[15] = (p.r8(p.r[24]) as i8 as i32) as u32;
                p.r[3] = p.r[3] >> 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                let b_taken = p.r[3] != 0u32;
                p.w8(p.r[7], p.r[15] as u8);
                cur_pc = if b_taken { 0x80138FBC } else { 0x80138FDC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80138FDC => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                cur_pc = 0x80138FE0;
            }
            0x80138FE0 => {
                cyc += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[25] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = if b_taken { 0x8013900C } else { 0x80138FF0 };
            }
            0x80138FF0 => {
                cyc += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80138FF0 } else { 0x80139008 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139008 => {
                cyc += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x8013900C;
            }
            0x8013900C => {
                cyc += 5;
                                p.r[15] = p.r[24] << 29;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x80139020;
            }
            0x80139020 => {
                cyc += 6;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7], p.r[2] as u8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7], p.r[11] as u8);
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x80139038;
            }
            0x80139038 => {
                cyc += 8;
                p.r[14] = p.r32(p.r[12]);
                p.r[7] = p.r[29].wrapping_add(0x00000267);
                p.w8(p.r[7], p.r[14] as u8);
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[6] = 0x00000001;
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x80139058;
            }
            0x80139058 => {
                cyc += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                cur_pc = 0x8013905C;
            }
            0x8013905C => {
                cyc += 7;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[14] = p.r[25] << 29;
                p.r[7] = p.r32(p.r[12]);
                p.r[24] = p.r[14] >> 31;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                let b_taken = p.r[24] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                cur_pc = if b_taken { 0x801390A8 } else { 0x80139078 };
            }
            0x80139078 => {
                cyc += 5;
                p.r[15] = p.r[25] << 27;
                p.r[6] = p.r8(p.r[7]) as u32;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x8013908C;
            }
            0x8013908C => {
                cyc += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[1] = if (p.r[24] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x801390A0;
            }
            0x801390A0 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[24];
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x801390A8;
            }
            0x801390A8 => {
                cyc += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[25] << 27;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] != 0u32;
                cur_pc = if b_taken { 0x80139104 } else { 0x801390C0 };
            }
            0x801390C0 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[7];
                p.r[31] = 0x801390DC;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.cycles = cyc; p.pc = 0x801393F8; return;
            }
            0x801390DC => {
                cyc += 10;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[11] = 0x00000030;
                p.r[13] = 0x00000020;
                p.r[31] = 0xFFFFFFFE;
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x80139104;
            }
            0x80139104 => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[7];
                p.r[5] = 0x00000000;
                p.r[31] = 0x80139128;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.cycles = cyc; p.pc = 0x80139408; return;
            }
            0x80139128 => {
                cyc += 9;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[11] = 0x00000030;
                p.r[13] = 0x00000020;
                let b_taken = p.r[2] == 0u32;
                p.r[31] = 0xFFFFFFFE;
                cur_pc = if b_taken { 0x80139154 } else { 0x8013914C };
            }
            0x8013914C => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[2].wrapping_sub(p.r[7]);
                if b_taken { p.cycles = cyc; p.pc = 0x801392E4; return; }
                cur_pc = 0x80139154;
            }
            0x80139154 => {
                cyc += 3;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000005C));
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                if b_taken { p.cycles = cyc; p.pc = 0x801392E8; return; }
                cur_pc = 0x80139160;
            }
            0x80139160 => {
                cyc += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[7] = p.r32(p.r[12]);
                p.r[25] = p.r[24] << 26;
                p.r[15] = p.r[25] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x80139180; return; }
                cur_pc = 0x80139178;
            }
            0x80139178 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.w16(p.r[7], p.r[10] as u16);
                p.cycles = cyc; p.pc = if b_taken { 0x8013939C } else { 0x80139180 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139180(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139180 => {
                cyc += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[14] << 25;
                p.r[25] = p.r[24] >> 31;
                let b_taken = p.r[25] == 0u32;
                cur_pc = if b_taken { 0x801391A0 } else { 0x80139198 };
            }
            0x80139198 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[7], p.r[10]);
                if b_taken { p.cycles = cyc; p.pc = 0x8013939C; return; }
                cur_pc = 0x801391A0;
            }
            0x801391A0 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[7], p.r[10]);
                if b_taken { p.cycles = cyc; p.pc = 0x8013939C; return; }
                cur_pc = 0x801391A8;
            }
            0x801391A8 => {
                cyc += 1;
                p.r[1] = 0x00000025;
                cur_pc = 0x801391AC;
            }
            0x801391AC => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                cur_pc = if b_taken { 0x801391E4 } else { 0x801391B4 };
            }
            0x801391B4 => {
                cyc += 11;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                if b_taken { p.cycles = cyc; p.pc = 0x801393D8; return; }
                cur_pc = 0x801391E0;
            }
            0x801391E0 => {
                cyc += 1;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                cur_pc = 0x801391E4;
            }
            0x801391E4 => {
                cyc += 2;
                                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                cur_pc = 0x801391EC;
            }
            0x801391EC => {
                cyc += 4;
                p.w8(p.r[9], p.r[2] as u8);
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8013939C; return; }
                cur_pc = 0x801391FC;
            }
            0x801391FC => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[23];
                p.r[1] = if (p.r[2] as i32) < 111 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80139160; return; }
                cur_pc = 0x80139204;
            }
            0x80139204 => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x00000075;
                if b_taken { p.cycles = cyc; p.pc = 0x8013928C; return; }
                cur_pc = 0x8013920C;
            }
            0x8013920C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[30];
                p.r[1] = if (p.r[2] as i32) < 101 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80138BD4; return; }
                cur_pc = 0x80139214;
            }
            0x80139214 => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x00000058;
                cur_pc = if b_taken { 0x80139250 } else { 0x8013921C };
            }
            0x8013921C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 89 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80138EE4; return; }
                cur_pc = 0x80139224;
            }
            0x80139224 => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x0000004C;
                cur_pc = if b_taken { 0x8013923C } else { 0x8013922C };
            }
            0x8013922C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                if b_taken { p.cycles = cyc; p.pc = 0x80138BB8; return; }
                cur_pc = 0x80139234;
            }
            0x80139234 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                cur_pc = if b_taken { 0x801391AC } else { 0x8013923C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013923C => {
                cyc += 3;
                p.r[1] = 0x00000063;
                let b_taken = p.r[2] == p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x80139038; return; }
                cur_pc = 0x80139248;
            }
            0x80139248 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                cur_pc = if b_taken { 0x801391AC } else { 0x80139250 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139250 => {
                cyc += 3;
                p.r[1] = 0x00000069;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 106 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80138BD4; return; }
                cur_pc = 0x8013925C;
            }
            0x8013925C => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x00000068;
                cur_pc = if b_taken { 0x80139274 } else { 0x80139264 };
            }
            0x80139264 => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                if b_taken { p.cycles = cyc; p.pc = 0x80138B78; return; }
                cur_pc = 0x8013926C;
            }
            0x8013926C => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                cur_pc = if b_taken { 0x801391AC } else { 0x80139274 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139274 => {
                cyc += 3;
                p.r[1] = 0x0000006C;
                let b_taken = p.r[2] == p.r[1];
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.cycles = cyc; p.pc = if b_taken { 0x80138B98 } else { 0x80139280 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139280 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x801391AC; return; }
                cur_pc = 0x80139288;
            }
            0x80139288 => {
                cyc += 1;
                p.r[1] = 0x00000075;
                cur_pc = 0x8013928C;
            }
            0x8013928C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 118 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80138C58; return; }
                cur_pc = 0x80139294;
            }
            0x80139294 => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x00000070;
                cur_pc = if b_taken { 0x801392D0 } else { 0x8013929C };
            }
            0x8013929C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80138EA8; return; }
                cur_pc = 0x801392A4;
            }
            0x801392A4 => {
                cyc += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0x0000006F;
                cur_pc = if b_taken { 0x801392BC } else { 0x801392AC };
            }
            0x801392AC => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                if b_taken { p.cycles = cyc; p.pc = 0x80138D80; return; }
                cur_pc = 0x801392B4;
            }
            0x801392B4 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x801391AC; return; }
                cur_pc = 0x801392BC;
            }
            0x801392BC => {
                cyc += 3;
                p.r[1] = 0x00000073;
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                if b_taken { p.cycles = cyc; p.pc = 0x8013905C; return; }
                cur_pc = 0x801392C8;
            }
            0x801392C8 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x801391AC; return; }
                cur_pc = 0x801392D0;
            }
            0x801392D0 => {
                cyc += 3;
                p.r[1] = 0x00000078;
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                if b_taken { p.cycles = cyc; p.pc = 0x80138F00; return; }
                cur_pc = 0x801392DC;
            }
            0x801392DC => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x801391AC; return; }
                cur_pc = 0x801392E4;
            }
            0x801392E4 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                cur_pc = 0x801392E8;
            }
            0x801392E8 => {
                cyc += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                cur_pc = if b_taken { 0x8013932C } else { 0x801392F8 };
            }
            0x801392F8 => {
                cyc += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & 0x1;
                let b_taken = p.r[25] != 0u32;
                cur_pc = if b_taken { 0x8013932C } else { 0x8013930C };
            }
            0x8013930C => {
                cyc += 8;
                p.w8(p.r[9], p.r[13] as u8);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[14] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                let b_taken = p.r[1] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[14]);
                cur_pc = if b_taken { 0x8013930C } else { 0x8013932C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013932C => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000278), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[9];
                p.r[5] = p.r[7];
                p.r[31] = 0x80139348;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.cycles = cyc; p.pc = 0x80139418; return;
            }
            0x80139348 => {
                cyc += 11;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[1] = if (p.r[6] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                p.r[11] = 0x00000030;
                p.r[13] = 0x00000020;
                p.r[31] = 0xFFFFFFFE;
                let b_taken = p.r[1] == 0u32;
                p.r[10] = p.r[10].wrapping_add(p.r[6]);
                cur_pc = if b_taken { 0x8013939C } else { 0x80139374 };
            }
            0x80139374 => {
                cyc += 3;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                                p.r[9] = p.r[25].wrapping_add(p.r[10]);
                cur_pc = 0x80139380;
            }
            0x80139380 => {
                cyc += 7;
                p.w8(p.r[9], p.r[13] as u8);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[15] as i32) { 1 } else { 0 };
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                let b_taken = p.r[1] != 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80139380 } else { 0x8013939C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013939C => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                let b_taken = p.r[2] != 0u32;
                p.r[1] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x80138938; return; }
                cur_pc = 0x801393AC;
            }
            0x801393AC => {
                cyc += 10;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000024));
                                cur_pc = 0x801393D4;
            }
            0x801393D4 => {
                cyc += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                cur_pc = 0x801393D8;
            }
            0x801393D8 => {
                cyc += 7;
                p.r[2] = p.r[10];
                p.r[24] = p.r[14].wrapping_add(p.r[10]);
                p.w8(p.r[24], 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[29] = p.r[29].wrapping_add(0x00000280);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801393f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801393F8 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000001B;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139408 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000002E;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139418 => {
                cyc += 3;
                p.r[1] = if p.r[4] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[2] = p.r[6];
                cur_pc = if b_taken { 0x80139460 } else { 0x80139424 };
            }
            0x80139424 => {
                cyc += 3;
                p.r[2] = p.r[6];
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80139484 } else { 0x80139430 };
            }
            0x80139430 => {
                cyc += 2;
                p.r[3] = p.r[4].wrapping_add(p.r[6]);
                p.r[7] = p.r[5].wrapping_add(p.r[6]);
                cur_pc = 0x80139438;
            }
            0x80139438 => {
                cyc += 7;
                p.r[14] = p.r8(p.r[7]) as u32;
                p.r[2] = p.r[6];
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) > 0;
                p.w8(p.r[3].wrapping_add(0x00000001), p.r[14] as u8);
                cur_pc = if b_taken { 0x80139438 } else { 0x80139454 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139454 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                cur_pc = if b_taken { 0x80139484 } else { 0x8013945C };
            }
            0x8013945C => {
                cyc += 1;
                p.r[2] = p.r[6];
                cur_pc = 0x80139460;
            }
            0x80139460 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80139484 } else { 0x80139468 };
            }
            0x80139468 => {
                cyc += 7;
                p.r[15] = p.r8(p.r[5]) as u32;
                p.r[2] = p.r[6];
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) > 0;
                p.w8(p.r[4].wrapping_add(0xFFFFFFFF), p.r[15] as u8);
                cur_pc = if b_taken { 0x80139468 } else { 0x80139484 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139484 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139498 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x801394B4 } else { 0x801394AC };
            }
            0x801394AC => {
                cyc += 2;
                p.r[31] = 0x801394B4;
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x801394B4 => {
                cyc += 2;
                p.r[31] = 0x801394BC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801396EC; return;
            }
            0x801394BC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801394D0 => {
                cyc += 5;
                p.r[6] = p.r[4];
                p.r[5] = 0x80160000;
                p.r[5] = 0x801649B0;
                p.r[3] = 0x0000000F;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x801394E4;
            }
            0x801394E4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6], p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801394E4 } else { 0x801394FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801394FC => {
                cyc += 5;
                p.r[6] = p.r[4].wrapping_add(0x00000040);
                p.r[5] = 0x80160000;
                p.r[5] = 0x801649F0;
                p.r[3] = 0x0000000F;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x80139510;
            }
            0x80139510 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6], p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80139510 } else { 0x80139528 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139528 => {
                cyc += 5;
                p.r[6] = p.r[4].wrapping_add(0x00000080);
                p.r[5] = 0x80160000;
                p.r[5] = 0x80164A34;
                p.r[3] = 0x0000001F;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x8013953C;
            }
            0x8013953C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6], p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013953C } else { 0x80139554 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139554 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013955C => {
                cyc += 5;
                p.r[6] = 0x80160000;
                p.r[6] = 0x801649B0;
                p.r[5] = p.r[4];
                p.r[3] = 0x0000000F;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x80139570;
            }
            0x80139570 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6], p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x80139588; return; }
                cur_pc = 0x80139570;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139588(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139588 => {
                cyc += 5;
                p.r[6] = 0x80160000;
                p.r[6] = 0x801649F0;
                p.r[5] = p.r[4].wrapping_add(0x00000040);
                p.r[3] = 0x0000000F;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x8013959C;
            }
            0x8013959C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6], p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013959C } else { 0x801395B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801395B4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801395BC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801395C8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[5] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x801395EC } else { 0x801395D8 };
            }
            0x801395D8 => {
                cyc += 5;
                p.r[3] = 0xF7FF0000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0xF7FFFFFF;
                p.r[2] = p.r[2] & p.r[3];
                cur_pc = 0x801395F8;
            }
            0x801395EC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] | p.r[3];
                cur_pc = 0x801395F8;
            }
            0x801395F8 => {
                cyc += 4;
                p.w32(p.r[4], p.r[2]);
                p.r[2] = p.r[5] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x02000000;
                cur_pc = if b_taken { 0x80139614 } else { 0x80139608 };
            }
            0x80139608 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                p.r[2] = p.r[2] | p.r[3];
                cur_pc = 0x80139624;
            }
            0x80139614 => {
                cyc += 4;
                p.r[3] = 0xFDFF0000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0xFDFFFFFF;
                p.r[2] = p.r[2] & p.r[3];
                cur_pc = 0x80139624;
            }
            0x80139624 => {
                cyc += 4;
                p.w32(p.r[4], p.r[2]);
                p.r[5] = p.r16(p.r[4]) as u32;
                p.r[31] = 0x80139634;
                p.cycles = cyc; p.pc = 0x801397F4; return;
            }
            0x80139634 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139644 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139654;
                p.cycles = cyc; p.pc = 0x80139888; return;
            }
            0x80139654 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139664 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139674;
                p.cycles = cyc; p.pc = 0x80139918; return;
            }
            0x80139674 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139684 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139694;
                p.cycles = cyc; p.pc = 0x801399B0; return;
            }
            0x80139694 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801396A4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[31] = 0x801396B8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x801396B8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801396C8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[31] = 0x801396DC;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x801396DC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801396EC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4];
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x80139710; return; }
                cur_pc = 0x801396FC;
            }
            0x801396FC => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80139774 } else { 0x80139708 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139708(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139708 => {
                cyc += 2;
                cur_pc = 0x801397CC;
            }
            0x80139710 => {
                cyc += 19;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                p.r[2] = 0x80000000;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592AF];
                p.r[4] = 0x80160000;
                p.r[4] = 0x801649AC;
                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                p.r[5] = 0x00000020;
                p.w32(p.r[2], 0u32);
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                p.r[2] = 0x60000000;
                p.w32(p.r[3], p.r[2]);
                p.r[31] = 0x8013975C;
                p.cycles = cyc; p.pc = 0x801397F4; return;
            }
            0x8013975C => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x80164A30;
                p.r[31] = 0x8013976C;
                p.r[5] = 0x00000020;
                p.cycles = cyc; p.pc = 0x801397F4; return;
            }
            0x8013976C => {
                cyc += 2;
                cur_pc = 0x801397E4;
            }
            0x80139774 => {
                cyc += 22;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592AF];
                                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = 0x60000000;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x801397E4;
            }
            0x801397CC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D03D0;
                p.r[31] = 0x801397DC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x801397DC => {
                cyc += 2;
                p.r[31] = 0x801397E4;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x801397E4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801397F4 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80139810;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x80139918; return;
            }
            0x80139810 => {
                cyc += 30;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BB];
                p.r[16] = p.r[16] >> 5;
                p.r[2] = p.r32(p.r[3]);
                p.r[16] = p.r[16] << 16;
                p.r[2] = p.r[2] | 0x88;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592AD];
                p.r[2] = p.r[17].wrapping_add(0x00000004);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592AE];
                p.r[16] = p.r[16] | 0x20;
                p.w32(p.r[2], p.r[16]);
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592B9];
                p.r[2] = p.r32(p.r[17]);
                p.r[4] = 0x01000000;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592AF];
                p.r[4] = 0x01000201;
                p.w32(p.r[2], p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139888 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x801398A4;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x801399B0; return;
            }
            0x801398A4 => {
                cyc += 29;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BB];
                                p.r[2] = p.r32(p.r[3]);
                p.r[16] = p.r[16] >> 5;
                p.r[2] = p.r[2] | 0x88;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                p.r[16] = p.r[16] << 16;
                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B0];
                p.r[16] = p.r[16] | 0x20;
                p.w32(p.r[2], p.r[17]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B1];
                p.r[3] = 0x01000000;
                p.w32(p.r[2], p.r[16]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                p.r[3] = 0x01000200;
                p.w32(p.r[2], p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139918 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                p.r[2] = 0x00100000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                p.r[3] = 0x20000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801399A0 } else { 0x80139944 };
            }
            0x80139944 => {
                cyc += 1;
                p.r[4] = 0xFFFFFFFF;
                cur_pc = 0x80139948;
            }
            0x80139948 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80139980 } else { 0x80139968 };
            }
            0x80139968 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D03EC;
                p.r[31] = 0x80139978;
                p.cycles = cyc; p.pc = 0x80139A48; return;
            }
            0x80139978 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801399A0;
            }
            0x80139980 => {
                cyc += 8;
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592BA];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80139948 } else { 0x801399A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801399A0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801399B0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592B2];
                p.r[2] = 0x00100000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80139A38; return; }
                cur_pc = 0x801399DC;
            }
            0x801399DC => {
                cyc += 1;
                p.r[4] = 0xFFFFFFFF;
                cur_pc = 0x801399E0;
            }
            0x801399E0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x80139A18; return; }
                cur_pc = 0x80139A00;
            }
            0x80139A00 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D03FC;
                p.r[31] = 0x80139A10;
                p.cycles = cyc; p.pc = 0x80139A48; return;
            }
            0x80139A10 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80139A38; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139a18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139A18 => {
                cyc += 8;
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801399E0; return; }
                cur_pc = 0x80139A38;
            }
            0x80139A38 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139A48 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[4];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D046C;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80139A64;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80139A64 => {
                cyc += 23;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D040C;
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592BA];
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592AF];
                p.r[16] = p.r32(p.r[2]);
                p.r[5] = p.r32(p.r[3]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592AD];
                p.r[5] = p.r[5] >> 24;
                p.r[6] = p.r32(p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B0];
                p.r[5] = p.r[5] & 0x1;
                p.r[2] = p.r32(p.r[2]);
                p.r[6] = p.r[6] >> 24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[7] = p.r32(p.r[3]);
                p.r[31] = 0x80139AC0;
                p.r[6] = p.r[6] & 0x1;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80139AC0 => {
                cyc += 21;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0434;
                p.r[5] = !p.r[16];
                p.r[5] = p.r[5] >> 31;
                p.r[6] = p.r[16] >> 30;
                p.r[6] = p.r[6] & 0x1;
                p.r[7] = p.r[16] >> 29;
                p.r[7] = p.r[7] & 0x1;
                p.r[2] = p.r[16] >> 28;
                p.r[2] = p.r[2] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[16] >> 27;
                p.r[2] = p.r[2] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[16] >> 25;
                p.r[2] = p.r[2] & 0x1;
                p.r[16] = p.r[16] >> 23;
                p.r[16] = p.r[16] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x80139B14;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[16]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80139B14 => {
                cyc += 26;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BA];
                p.r[2] = 0x80000000;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592AF];
                                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592B2];
                                p.w32(p.r[2], 0u32);
                p.r[2] = 0x00000000;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592B2];
                p.r[4] = 0x80160000;
                p.r[4] = p.ram[0x592BA];
                p.r[3] = p.r32(p.r[3]);
                                p.r[3] = 0x60000000;
                p.w32(p.r[4], p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139B7C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139B8C;
                p.cycles = cyc; p.pc = 0x80139BEC; return;
            }
            0x80139B8C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139B9C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80139BB8;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x80139C1C; return;
            }
            0x80139BB8 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80139BD4 } else { 0x80139BC8 };
            }
            0x80139BC8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80139BD4;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80139F50; return;
            }
            0x80139BD4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139BEC => {
                cyc += 4;
                p.r[3] = 0x80160000;
                p.r[3] = p.ram[0x592BC];
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80139C04 } else { 0x80139BFC };
            }
            0x80139BFC => {
                cyc += 2;
                p.r[2] = p.r[4] << 1;
                cur_pc = 0x80139C0C;
            }
            0x80139C04 => {
                cyc += 2;
                p.r[2] = 0x00FF0000;
                p.r[2] = 0x00FFFFFF;
                cur_pc = 0x80139C0C;
            }
            0x80139C0C => {
                cyc += 4;
                p.r[1] = 0x80160000;
                p.w32_ram(0x592BC, p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139C1C => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80139C60 } else { 0x80139C24 };
            }
            0x80139C24 => {
                cyc += 15;
                p.r[5] = 0x80160000;
                p.r[5] = p.ram[0x592BD];
                p.r[10] = 0x80160000;
                p.r[10] = p.ram[0x592BE];
                p.r[8] = 0x80160000;
                p.r[8] = p.ram[0x592BF];
                p.r[4] = 0x80160000;
                p.r[4] = p.ram[0x592C0];
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592BC];
                p.r[6] = 0x80160000;
                p.r[6] = p.ram[0x592C1];
                p.r[2] = p.r[2] << 1;
                p.r[11] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80139CF8; return;
            }
            0x80139C60 => {
                cyc += 18;
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x592BC];
                p.r[3] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << 1;
                p.r[11] = p.r[5].wrapping_add(p.r[2]);
                p.w16(p.r[5], p.r[3] as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[5], p.r[2] as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[10] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[3] = p.r16(p.r[4]) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80139CB4 } else { 0x80139CA8 };
            }
            0x80139CA8 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80139F48; return; }
                cur_pc = 0x80139CB4;
            }
            0x80139CB4 => {
                cyc += 12;
                p.r[8] = p.r[4].wrapping_add(0x00000004);
                p.r[6] = 0x0000000A;
                p.r[9] = p.r[5];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[7] = p.r[10] << 10;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[4] = p.r[2] | p.r[3];
                p.r[3] = p.r[4] >> 22;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[4] = p.r[4] << 10;
                cur_pc = if b_taken { 0x80139CEC } else { 0x80139CE4 };
            }
            0x80139CE4 => {
                cyc += 2;
                p.r[2] = p.r[7] | p.r[3];
                cur_pc = 0x80139CF4;
            }
            0x80139CEC => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.r[2] = p.r[7] | p.r[2];
                cur_pc = 0x80139CF4;
            }
            0x80139CF4 => {
                cyc += 1;
                p.w16(p.r[9], p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80139CF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139cf8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139CF8 => {
                cyc += 1;
                p.r[2] = p.r[4] >> 19;
                cur_pc = 0x80139CFC;
            }
            0x80139CFC => {
                cyc += 8;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80165B08;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] >> 15;
                cur_pc = if b_taken { 0x80139D50 } else { 0x80139D1C };
            }
            0x80139D1C => {
                cyc += 8;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80175B08;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(0x00000008);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 8;
                cur_pc = if b_taken { 0x80139D50 } else { 0x80139D3C };
            }
            0x80139D3C => {
                cyc += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                cur_pc = 0x80139D50;
            }
            0x80139D50 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[7]) as u32;
                                p.r[4] = p.r[4] << (p.r[2] & 31);
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80139D80 } else { 0x80139D6C };
            }
            0x80139D6C => {
                cyc += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                cur_pc = 0x80139D80;
            }
            0x80139D80 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000FE00;
                if b_taken { p.cycles = cyc; p.pc = 0x80139E74; return; }
                cur_pc = 0x80139D9C;
            }
            0x80139D9C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = p.r[4] >> 22;
                cur_pc = if b_taken { 0x80139DEC } else { 0x80139DA4 };
            }
            0x80139DA4 => {
                cyc += 3;
                p.r[2] = 0x000001FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x80139F00; return; }
                cur_pc = 0x80139DB0;
            }
            0x80139DB0 => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x0000000A);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 10;
                cur_pc = if b_taken { 0x80139DD4 } else { 0x80139DC0 };
            }
            0x80139DC0 => {
                cyc += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                cur_pc = 0x80139DD4;
            }
            0x80139DD4 => {
                cyc += 4;
                p.r[9] = p.r[5];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[7] = p.r[10] << 10;
                if b_taken { p.cycles = cyc; p.pc = 0x80139ED8; return; }
                cur_pc = 0x80139DE4;
            }
            0x80139DE4 => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.cycles = cyc; p.pc = 0x80139EE4; return;
            }
            0x80139DEC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80139E74; return; }
                cur_pc = 0x80139E08;
            }
            0x80139E08 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80139E20 } else { 0x80139E10 };
            }
            0x80139E10 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] >> 19;
                cur_pc = if b_taken { 0x80139CFC } else { 0x80139E18 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139E18 => {
                cyc += 2;
                cur_pc = 0x80139E2C;
            }
            0x80139E20 => {
                cyc += 3;
                p.r[2] = 0x0000FE00;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[4] >> 22;
                cur_pc = if b_taken { 0x80139DA4 } else { 0x80139E2C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139E2C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80139E74; return; }
                cur_pc = 0x80139E48;
            }
            0x80139E48 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80139E60 } else { 0x80139E50 };
            }
            0x80139E50 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] >> 19;
                cur_pc = if b_taken { 0x80139CFC } else { 0x80139E58 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139E58 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                cur_pc = 0x80139CFC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139E60 => {
                cyc += 3;
                p.r[2] = 0x0000FE00;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[4] >> 22;
                if b_taken { p.cycles = cyc; p.pc = 0x80139E98; return; }
                cur_pc = 0x80139E6C;
            }
            0x80139E6C => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                cur_pc = 0x80139CF8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139e74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80139E74 => {
                cyc += 9;
                p.r[2] = p.r[4] >> 16;
                p.r[4] = p.r[4] << 16;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.cycles = cyc; p.pc = 0x80139CF8; return;
            }
            0x80139E98 => {
                cyc += 3;
                p.r[2] = 0x000001FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80139F00 } else { 0x80139EA4 };
            }
            0x80139EA4 => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x0000000A);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 10;
                cur_pc = if b_taken { 0x80139EC8 } else { 0x80139EB4 };
            }
            0x80139EB4 => {
                cyc += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                cur_pc = 0x80139EC8;
            }
            0x80139EC8 => {
                cyc += 4;
                p.r[9] = p.r[5];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[7] = p.r[10] << 10;
                cur_pc = if b_taken { 0x80139EE0 } else { 0x80139ED8 };
            }
            0x80139ED8 => {
                cyc += 2;
                p.r[2] = p.r[7] | p.r[3];
                cur_pc = 0x80139EE8;
            }
            0x80139EE0 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                cur_pc = 0x80139EE4;
            }
            0x80139EE4 => {
                cyc += 1;
                p.r[2] = p.r[7] | p.r[2];
                cur_pc = 0x80139EE8;
            }
            0x80139EE8 => {
                cyc += 4;
                p.w16(p.r[9], p.r[2] as u16);
                p.r[2] = if p.r[11] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80139F20 } else { 0x80139EF8 };
            }
            0x80139EF8 => {
                cyc += 2;
                p.r[2] = p.r[4] >> 19;
                p.cycles = cyc; p.pc = 0x80139CFC; return;
            }
            0x80139F00 => {
                cyc += 2;
                p.r[2] = 0x0000FE00;
                p.r[3] = 0x0000003F;
                cur_pc = 0x80139F08;
            }
            0x80139F08 => {
                cyc += 4;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80139F08 } else { 0x80139F18 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80139F18 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x80139F48;
            }
            0x80139F20 => {
                cyc += 10;
                p.r[1] = 0x80160000;
                p.w32_ram(0x592BD, p.r[5]);
                p.r[1] = 0x80160000;
                p.w32_ram(0x592BE, p.r[10]);
                p.r[1] = 0x80160000;
                p.w32_ram(0x592BF, p.r[8]);
                p.r[1] = 0x80160000;
                p.w32_ram(0x592C0, p.r[4]);
                p.r[1] = 0x80160000;
                p.w32_ram(0x592C1, p.r[6]);
                cur_pc = 0x80139F48;
            }
            0x80139F48 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80139F50 => {
                cyc += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[1] = 0x801F0000;
                p.w32_ram(0x7D6A3, 0u32);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696B8, 0u32);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB3C, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6C72F, 0u32);
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[17] = p.r16(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[3] = p.r16(p.r[4]) as u32;
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80139FD4 } else { 0x80139FBC };
            }
            0x80139FBC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D047C;
                p.r[31] = 0x80139FCC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80139FCC => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8013A314; return;
            }
            0x80139FD4 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, 0u32);
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r[4].wrapping_add(0x00000004);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[3]);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                p.r[31] = 0x8013A008;
                p.cycles = cyc; p.pc = 0x8013A32C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

