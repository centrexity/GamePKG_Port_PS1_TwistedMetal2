// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010CEAC {
        if v_pc < 0x8010C724 {
            if v_pc >= 0x8010C020 && v_pc <= 0x8010C248 { f_8010c020(p); return; }
            if v_pc >= 0x8010C258 && v_pc <= 0x8010C364 { f_8010c258(p); return; }
            if v_pc >= 0x8010C374 && v_pc <= 0x8010C49C { f_8010c374(p); return; }
            if v_pc >= 0x8010C4C4 && v_pc <= 0x8010C5C4 { f_8010c4c4(p); return; }
            if v_pc >= 0x8010C5CC && v_pc <= 0x8010C71C { f_8010c5cc(p); return; }
        } else {
            if v_pc >= 0x8010C724 && v_pc <= 0x8010C840 { f_8010c724(p); return; }
            if v_pc >= 0x8010C844 && v_pc <= 0x8010C954 { f_8010c844(p); return; }
            if v_pc >= 0x8010C95C && v_pc <= 0x8010CA5C { f_8010c95c(p); return; }
            if v_pc >= 0x8010CA60 && v_pc <= 0x8010CBA4 { f_8010ca60(p); return; }
            if v_pc >= 0x8010CBB4 && v_pc <= 0x8010CE90 { f_8010cbb4(p); return; }
        }
    } else {
        if v_pc < 0x8010D884 {
            if v_pc >= 0x8010CEAC && v_pc <= 0x8010D1A8 { f_8010ceac(p); return; }
            if v_pc >= 0x8010D1B4 && v_pc <= 0x8010D308 { f_8010d1b4(p); return; }
            if v_pc >= 0x8010D334 && v_pc <= 0x8010D4F8 { f_8010d334(p); return; }
            if v_pc >= 0x8010D500 && v_pc <= 0x8010D65C { f_8010d500(p); return; }
            if v_pc >= 0x8010D668 && v_pc <= 0x8010D830 { f_8010d668(p); return; }
        } else {
            if v_pc >= 0x8010D884 && v_pc <= 0x8010D994 { f_8010d884(p); return; }
            if v_pc >= 0x8010D99C && v_pc <= 0x8010DB50 { f_8010d99c(p); return; }
            if v_pc >= 0x8010DB5C && v_pc <= 0x8010DE30 { f_8010db5c(p); return; }
            if v_pc >= 0x8010DE54 && v_pc <= 0x8010DFCC { f_8010de54(p); return; }
            if v_pc >= 0x8010DFD4 && v_pc <= 0x8010DFF4 { f_8010dfd4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8010c020(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C020 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x8010C040;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8010C118; return;
            }
            0x8010C040 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x8010C0F8 } else { 0x8010C050 };
            }
            0x8010C050 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x000042C4), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000042C8), 0u32 as u16);
                p.r[3] = p.r32(p.r[19]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042CC), p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042D0), p.r[3]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[18] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801842D8;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042D4), p.r[4]);
                cur_pc = 0x8010C0B4;
            }
            0x8010C0B4 => {
                cyc += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0x000000CC;
                p.r[6] = 0x000000CC;
                p.r[31] = 0x8010C0C8;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8010C0C8 => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[31] = 0x8010C0D8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111F48; return;
            }
            0x8010C0D8 => {
                cyc += 4;
                p.w32(p.r[17], p.r[2]);
                p.r[4] = p.r[16];
                p.r[31] = 0x8010C0E8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x8010C0E8 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8010C0B4 } else { 0x8010C0F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010C0F8 => {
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
            0x8010C118 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x610B1] as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8010C158 } else { 0x8010C12C };
            }
            0x8010C12C => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8010C130;
            }
            0x8010C130 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C158 } else { 0x8010C13C };
            }
            0x8010C13C => {
                cyc += 7;
                p.r[4] = p.r[4].wrapping_add(0x00000028);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x000042C4)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8010C130 } else { 0x8010C158 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010C158 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010C160 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[31] = 0x8010C190;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010C190 => {
                cyc += 2;
                p.r[31] = 0x8010C198;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010C198 => {
                cyc += 5;
                p.r[23] = p.r[2];
                p.r[30] = 0x00000000;
                p.r[21] = 0x80180000;
                p.r[21] = 0x801842CC;
                p.r[20] = 0x00000000;
                cur_pc = 0x8010C1AC;
            }
            0x8010C1AC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x000042C4)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CA6C; return; }
                cur_pc = 0x8010C1C4;
            }
            0x8010C1C4 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000042C8)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x000042C8), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 16;
                cur_pc = if b_taken { 0x8010C248 } else { 0x8010C1F8 };
            }
            0x8010C1F8 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w8(p.r[1].wrapping_add(0x000042C4), 0u32 as u8);
                p.r[18] = 0x00000000;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801842D8;
                p.r[3] = p.r[20].wrapping_add(p.r[2]);
                cur_pc = 0x8010C214;
            }
            0x8010C214 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C230 } else { 0x8010C224 };
            }
            0x8010C224 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[3]);
                                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x8010C230;
            }
            0x8010C230 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8010C214 } else { 0x8010C240 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010C240 => {
                cyc += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = 0x8010CA70; return;
            }
            0x8010C248 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010CA6C } else { 0x8010C258 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c258(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C258 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C47C; return; }
                cur_pc = 0x8010C260;
            }
            0x8010C260 => {
                cyc += 1;
                p.r[19] = p.r[21];
                cur_pc = 0x8010C264;
            }
            0x8010C264 => {
                cyc += 2;
                p.r[31] = 0x8010C26C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010C26C => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010C278;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010C278 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[17] = p.r[2];
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C2A4 } else { 0x8010C2A0 };
            }
            0x8010C2A0 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010C2A4;
            }
            0x8010C2A4 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C2B4 } else { 0x8010C2B0 };
            }
            0x8010C2B0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C2B4;
            }
            0x8010C2B4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C2C4 } else { 0x8010C2C0 };
            }
            0x8010C2C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C2C4;
            }
            0x8010C2C4 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010C300 } else { 0x8010C2D0 };
            }
            0x8010C2D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C2EC } else { 0x8010C2E8 };
            }
            0x8010C2E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C2EC;
            }
            0x8010C2EC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C3A8; return; }
                cur_pc = 0x8010C2F8;
            }
            0x8010C2F8 => {
                cyc += 2;
                cur_pc = 0x8010C328;
            }
            0x8010C300 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C31C } else { 0x8010C318 };
            }
            0x8010C318 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C31C;
            }
            0x8010C31C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C3A8; return; }
                cur_pc = 0x8010C328;
            }
            0x8010C328 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C348 } else { 0x8010C344 };
            }
            0x8010C344 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C348;
            }
            0x8010C348 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C358 } else { 0x8010C354 };
            }
            0x8010C354 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C358;
            }
            0x8010C358 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C374; return; }
                cur_pc = 0x8010C364;
            }
            0x8010C364 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8010C384; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c374(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C374 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010C384;
            }
            0x8010C384 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C390 } else { 0x8010C38C };
            }
            0x8010C38C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C390;
            }
            0x8010C390 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C3D4 } else { 0x8010C3A0 };
            }
            0x8010C3A0 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010C470;
            }
            0x8010C3A8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C3C4 } else { 0x8010C3C0 };
            }
            0x8010C3C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C3C4;
            }
            0x8010C3C4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C3D4 };
            }
            0x8010C3D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C3E4 };
            }
            0x8010C3E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C3F4 };
            }
            0x8010C3F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C430 } else { 0x8010C404 };
            }
            0x8010C404 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C414 };
            }
            0x8010C414 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C430 };
            }
            0x8010C430 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C440 };
            }
            0x8010C440 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x000006FC);
                cur_pc = if b_taken { 0x8010C46C } else { 0x8010C450 };
            }
            0x8010C450 => {
                cyc += 6;
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x000000B6), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x8010C468;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x8010C468 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000080C), p.r[2]);
                cur_pc = 0x8010C46C;
            }
            0x8010C46C => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010C470;
            }
            0x8010C470 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C264; return; }
                cur_pc = 0x8010C47C;
            }
            0x8010C47C => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C654; return; }
                cur_pc = 0x8010C484;
            }
            0x8010C484 => {
                cyc += 1;
                p.r[19] = p.r[21];
                cur_pc = 0x8010C488;
            }
            0x8010C488 => {
                cyc += 2;
                p.r[31] = 0x8010C490;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010C490 => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010C49C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010C49C => {
                cyc += 10;
                p.r[4] = p.r32(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[17] = p.r[2];
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010C4C8 } else { 0x8010C4C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c4c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C4C4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010C4C8;
            }
            0x8010C4C8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C4D8 } else { 0x8010C4D4 };
            }
            0x8010C4D4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C4D8;
            }
            0x8010C4D8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C4E8 } else { 0x8010C4E4 };
            }
            0x8010C4E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C4E8;
            }
            0x8010C4E8 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010C524 } else { 0x8010C4F4 };
            }
            0x8010C4F4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C510 } else { 0x8010C50C };
            }
            0x8010C50C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C510;
            }
            0x8010C510 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C5CC; return; }
                cur_pc = 0x8010C51C;
            }
            0x8010C51C => {
                cyc += 2;
                cur_pc = 0x8010C54C;
            }
            0x8010C524 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C540 } else { 0x8010C53C };
            }
            0x8010C53C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C540;
            }
            0x8010C540 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C5CC; return; }
                cur_pc = 0x8010C54C;
            }
            0x8010C54C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C56C } else { 0x8010C568 };
            }
            0x8010C568 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C56C;
            }
            0x8010C56C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C57C } else { 0x8010C578 };
            }
            0x8010C578 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C57C;
            }
            0x8010C57C => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010C598 } else { 0x8010C588 };
            }
            0x8010C588 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010C5A8;
            }
            0x8010C598 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010C5A8;
            }
            0x8010C5A8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C5B4 } else { 0x8010C5B0 };
            }
            0x8010C5B0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C5B4;
            }
            0x8010C5B4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C5F8; return; }
                cur_pc = 0x8010C5C4;
            }
            0x8010C5C4 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010C648; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c5cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C5CC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C5E8 } else { 0x8010C5E4 };
            }
            0x8010C5E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C5E8;
            }
            0x8010C5E8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C644 } else { 0x8010C5F8 };
            }
            0x8010C5F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C644 } else { 0x8010C608 };
            }
            0x8010C608 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000008D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010C644 } else { 0x8010C618 };
            }
            0x8010C618 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000008F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000073C);
                cur_pc = if b_taken { 0x8010C644 } else { 0x8010C628 };
            }
            0x8010C628 => {
                cyc += 6;
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000086), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[31] = 0x8010C640;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x8010C640 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000084C), p.r[2]);
                cur_pc = 0x8010C644;
            }
            0x8010C644 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010C648;
            }
            0x8010C648 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C488; return; }
                cur_pc = 0x8010C654;
            }
            0x8010C654 => {
                cyc += 2;
                p.r[31] = 0x8010C65C;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x8010C65C => {
                cyc += 2;
                p.r[16] = p.r[21];
                p.r[17] = p.r[2];
                cur_pc = 0x8010C664;
            }
            0x8010C664 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010C808; return; }
                cur_pc = 0x8010C67C;
            }
            0x8010C67C => {
                cyc += 18;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0FC;
                p.r[2] = p.ram[0x33C3F];
                p.r[3] = p.ram[0x33C40];
                p.r[4] = p.ram[0x33C41];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C6C8 } else { 0x8010C6C4 };
            }
            0x8010C6C4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010C6C8;
            }
            0x8010C6C8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C6D8 } else { 0x8010C6D4 };
            }
            0x8010C6D4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C6D8;
            }
            0x8010C6D8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C6E8 } else { 0x8010C6E4 };
            }
            0x8010C6E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C6E8;
            }
            0x8010C6E8 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C724; return; }
                cur_pc = 0x8010C6F4;
            }
            0x8010C6F4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C710 } else { 0x8010C70C };
            }
            0x8010C70C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C710;
            }
            0x8010C710 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C7D0; return; }
                cur_pc = 0x8010C71C;
            }
            0x8010C71C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010C74C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c724(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C724 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C740 } else { 0x8010C73C };
            }
            0x8010C73C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C740;
            }
            0x8010C740 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010C7D0 } else { 0x8010C74C };
            }
            0x8010C74C => {
                cyc += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C770 } else { 0x8010C76C };
            }
            0x8010C76C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C770;
            }
            0x8010C770 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C780 } else { 0x8010C77C };
            }
            0x8010C77C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C780;
            }
            0x8010C780 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010C79C } else { 0x8010C78C };
            }
            0x8010C78C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010C7AC;
            }
            0x8010C79C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010C7AC;
            }
            0x8010C7AC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C7B8 } else { 0x8010C7B4 };
            }
            0x8010C7B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010C7B8;
            }
            0x8010C7B8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8010C800 } else { 0x8010C7C8 };
            }
            0x8010C7C8 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010C80C;
            }
            0x8010C7D0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C7F0 } else { 0x8010C7EC };
            }
            0x8010C7EC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C7F0;
            }
            0x8010C7F0 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8010C808 } else { 0x8010C800 };
            }
            0x8010C800 => {
                cyc += 2;
                p.r[31] = 0x8010C808;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x8010C808 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010C80C;
            }
            0x8010C80C => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x8010C664; return; }
                cur_pc = 0x8010C818;
            }
            0x8010C818 => {
                cyc += 2;
                p.r[18] = 0x00000001;
                p.r[17] = p.r[21];
                cur_pc = 0x8010C820;
            }
            0x8010C820 => {
                cyc += 2;
                p.r[31] = 0x8010C828;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C828 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[19] = p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010C844; return; }
                cur_pc = 0x8010C840;
            }
            0x8010C840 => {
                cyc += 1;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.cycles = cyc; p.pc = 0x8010C844; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c844(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C844 => {
                cyc += 2;
                p.r[31] = 0x8010C84C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C84C => {
                cyc += 6;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C868 } else { 0x8010C864 };
            }
            0x8010C864 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x8010C868;
            }
            0x8010C868 => {
                cyc += 2;
                p.r[31] = 0x8010C870;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C870 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C88C } else { 0x8010C888 };
            }
            0x8010C888 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C88C;
            }
            0x8010C88C => {
                cyc += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010C8D0 } else { 0x8010C898 };
            }
            0x8010C898 => {
                cyc += 2;
                p.r[31] = 0x8010C8A0;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C8A0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C8BC } else { 0x8010C8B8 };
            }
            0x8010C8B8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C8BC;
            }
            0x8010C8BC => {
                cyc += 3;
                p.r[3] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C9A8; return; }
                cur_pc = 0x8010C8C8;
            }
            0x8010C8C8 => {
                cyc += 2;
                cur_pc = 0x8010C900;
            }
            0x8010C8D0 => {
                cyc += 2;
                p.r[31] = 0x8010C8D8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C8D8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C8F4 } else { 0x8010C8F0 };
            }
            0x8010C8F0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C8F4;
            }
            0x8010C8F4 => {
                cyc += 3;
                p.r[3] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C9A8; return; }
                cur_pc = 0x8010C900;
            }
            0x8010C900 => {
                cyc += 2;
                p.r[31] = 0x8010C908;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C908 => {
                cyc += 6;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C924 } else { 0x8010C920 };
            }
            0x8010C920 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x8010C924;
            }
            0x8010C924 => {
                cyc += 2;
                p.r[31] = 0x8010C92C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C92C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C948 } else { 0x8010C944 };
            }
            0x8010C944 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C948;
            }
            0x8010C948 => {
                cyc += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C96C; return; }
                cur_pc = 0x8010C954;
            }
            0x8010C954 => {
                cyc += 2;
                p.r[31] = 0x8010C95C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c95c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010C95C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010C984;
            }
            0x8010C96C => {
                cyc += 2;
                p.r[31] = 0x8010C974;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C974 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010C984;
            }
            0x8010C984 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C990 } else { 0x8010C98C };
            }
            0x8010C98C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C990;
            }
            0x8010C990 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8010C9DC } else { 0x8010C9A0 };
            }
            0x8010C9A0 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010CA60; return;
            }
            0x8010C9A8 => {
                cyc += 2;
                p.r[31] = 0x8010C9B0;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C9B0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010C9CC } else { 0x8010C9C8 };
            }
            0x8010C9C8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010C9CC;
            }
            0x8010C9CC => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010CA5C } else { 0x8010C9DC };
            }
            0x8010C9DC => {
                cyc += 2;
                p.r[31] = 0x8010C9E4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C9E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CA5C } else { 0x8010C9F4 };
            }
            0x8010C9F4 => {
                cyc += 2;
                p.r[31] = 0x8010C9FC;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010C9FC => {
                cyc += 4;
                p.r[3] = 0x00000001;
                p.w32(p.r[2], p.r[3]);
                p.r[31] = 0x8010CA0C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010CA0C => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010CA18;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111E54; return;
            }
            0x8010CA18 => {
                cyc += 2;
                p.r[31] = 0x8010CA20;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010CA20 => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010CA2C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8010CA2C => {
                cyc += 2;
                p.r[31] = 0x8010CA34;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8010CA34 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x000013EC;
                cur_pc = if b_taken { 0x8010CA4C } else { 0x8010CA40 };
            }
            0x8010CA40 => {
                cyc += 3;
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                cur_pc = 0x8010CA54;
            }
            0x8010CA4C => {
                cyc += 2;
                p.r[5] = p.r[18];
                p.r[6] = 0x00000002;
                cur_pc = 0x8010CA54;
            }
            0x8010CA54 => {
                cyc += 2;
                p.r[31] = 0x8010CA5C;
                p.cycles = cyc; p.pc = 0x8014868C; return;
            }
            0x8010CA5C => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010CA60; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ca60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010CA60 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010C820; return; }
                cur_pc = 0x8010CA6C;
            }
            0x8010CA6C => {
                cyc += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000028);
                cur_pc = 0x8010CA70;
            }
            0x8010CA70 => {
                cyc += 4;
                p.r[30] = p.r[30].wrapping_add(0x00000001);
                p.r[2] = if (p.r[30] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000028);
                if b_taken { p.cycles = cyc; p.pc = 0x8010C1AC; return; }
                cur_pc = 0x8010CA80;
            }
            0x8010CA80 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[18] = 0x00000000;
                cur_pc = if b_taken { 0x8010CB50 } else { 0x8010CA88 };
            }
            0x8010CA88 => {
                cyc += 2;
                p.r[31] = 0x8010CA90;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010CA90 => {
                cyc += 2;
                p.r[31] = 0x8010CA98;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010CA98 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CB40 } else { 0x8010CAAC };
            }
            0x8010CAAC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F4));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8010CAF8 } else { 0x8010CABC };
            }
            0x8010CABC => {
                cyc += 2;
                p.r[31] = 0x8010CAC4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010CAC4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CAF8 } else { 0x8010CAD0 };
            }
            0x8010CAD0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CAF8 } else { 0x8010CAE4 };
            }
            0x8010CAE4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                cur_pc = 0x8010CAF8;
            }
            0x8010CAF8 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000016E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CB40 } else { 0x8010CB28 };
            }
            0x8010CB28 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x000000B6), 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000080C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CB40 } else { 0x8010CB3C };
            }
            0x8010CB3C => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x8010CB40;
            }
            0x8010CB40 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CA88 } else { 0x8010CB50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010CB50 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CC20; return; }
                cur_pc = 0x8010CB58;
            }
            0x8010CB58 => {
                cyc += 2;
                p.r[31] = 0x8010CB60;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010CB60 => {
                cyc += 2;
                p.r[31] = 0x8010CB68;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010CB68 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CC10; return; }
                cur_pc = 0x8010CB7C;
            }
            0x8010CB7C => {
                cyc += 2;
                p.r[31] = 0x8010CB84;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010CB84 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CBC8; return; }
                cur_pc = 0x8010CB90;
            }
            0x8010CB90 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CBC8; return; }
                cur_pc = 0x8010CBA4;
            }
            0x8010CBA4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010CBC8 } else { 0x8010CBB4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010cbb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010CBB4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000005A0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                cur_pc = 0x8010CBC8;
            }
            0x8010CBC8 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000051E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010CC10 } else { 0x8010CBF8 };
            }
            0x8010CBF8 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x00000086), 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000084C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CC10 } else { 0x8010CC0C };
            }
            0x8010CC0C => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x8010CC10;
            }
            0x8010CC10 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010CB58; return; }
                cur_pc = 0x8010CC20;
            }
            0x8010CC20 => {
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
            0x8010CC54 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDC0);
                p.r[9] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000023C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000234), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000230), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000022C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000228), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[16]);
                p.r[31] = 0x8010CC8C;
                p.w8(p.r[29].wrapping_add(0x000001E8), p.r[9] as u8);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010CC8C => {
                cyc += 2;
                p.r[31] = 0x8010CC94;
                p.w32(p.r[29].wrapping_add(0x000001D8), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010CC94 => {
                cyc += 12;
                p.r[9] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x000001F8), p.r[9]);
                p.r[9] = 0x80180000;
                p.r[9] = 0x80184888;
                p.r[23] = 0x8018488C;
                p.r[19] = 0x00000000;
                p.r[22] = 0x8018489C;
                p.r[30] = 0x80180000;
                p.r[30] = 0x801848A8;
                p.w32(p.r[29].wrapping_add(0x000001E0), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001D0), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[9]);
                cur_pc = 0x8010CCC4;
            }
            0x8010CCC4 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[23]) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8010DB08; return; }
                cur_pc = 0x8010CCD4;
            }
            0x8010CCD4 => {
                cyc += 23;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[9].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[23]) as i16 as i32) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = 0x00000190;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[4]);
                p.w8(p.r[29].wrapping_add(0x000001E8), 0u32 as u8);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2];
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[2] as u8);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CD34 } else { 0x8010CD30 };
            }
            0x8010CD30 => {
                cyc += 1;
                p.r[3] = 0x00000007;
                cur_pc = 0x8010CD34;
            }
            0x8010CD34 => {
                cyc += 18;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[3] as u8);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010CD7C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010CD7C => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[9] = 0x80180000;
                p.r[9] = 0x80184888;
                p.r[5] = 0x80184890;
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.r[6] = p.r[22];
                p.r[31] = 0x8010CDA4;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010CDA4 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[30];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x8010CDC0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010CDC0 => {
                cyc += 38;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000489C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A0));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.r[31] = 0x8010CE58;
                p.r[7] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x8014E66C; return;
            }
            0x8010CE58 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFD65);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFE6F);
                cur_pc = if b_taken { 0x8010CE7C } else { 0x8010CE70 };
            }
            0x8010CE70 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000028 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CE80 } else { 0x8010CE7C };
            }
            0x8010CE7C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), 0u32);
                cur_pc = 0x8010CE80;
            }
            0x8010CE80 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D170; return; }
                cur_pc = 0x8010CE90;
            }
            0x8010CE90 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010CF34 } else { 0x8010CEAC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ceac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010CEAC => {
                cyc += 6;
                p.r[4] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[4].wrapping_add(0xFFFFFE0C);
                p.r[2] = if p.r[2] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010CF34 } else { 0x8010CEC4 };
            }
            0x8010CEC4 => {
                cyc += 7;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000050)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010CEE0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x8010CEE0 => {
                cyc += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010CF34;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010CF34 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x8010D170 } else { 0x8010CF44 };
            }
            0x8010CF44 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[22];
                p.r[31] = 0x8010CF5C;
                p.r[6] = p.r[6].wrapping_add(0x000000A4);
                p.cycles = cyc; p.pc = 0x8010DB98; return;
            }
            0x8010CF5C => {
                cyc += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000488E)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[9].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488E)) as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8010CFC4 } else { 0x8010CF8C };
            }
            0x8010CF8C => {
                cyc += 14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00004888)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180AF4;
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[2] as u8);
                p.r[31] = 0x8010CFC4;
                p.r[5] = 0x00000064;
                p.cycles = cyc; p.pc = 0x80114C5C; return;
            }
            0x8010CFC4 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010CFF8 } else { 0x8010CFF4 };
            }
            0x8010CFF4 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000FFF);
                cur_pc = 0x8010CFF8;
            }
            0x8010CFF8 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[3] = ((p.r[4] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D034 } else { 0x8010D030 };
            }
            0x8010D030 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x8010D034;
            }
            0x8010D034 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D070 } else { 0x8010D06C };
            }
            0x8010D06C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x8010D070;
            }
            0x8010D070 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000001F8));
                p.r[6] = 0x00000001;
                p.r[9] = 0x80180000;
                p.r[9] = 0x801848A8;
                p.r[2] = p.r[19].wrapping_add(p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8010D0AC;
                p.r[7] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x8014E66C; return;
            }
            0x8010D0AC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFD65);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010D0C8 } else { 0x8010D0C4 };
            }
            0x8010D0C4 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), 0u32);
                cur_pc = 0x8010D0C8;
            }
            0x8010D0C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010D170 } else { 0x8010D0D8 };
            }
            0x8010D0D8 => {
                cyc += 38;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000489C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A0));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                cur_pc = 0x8010D170;
            }
            0x8010D170 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010D184;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x8010D184 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[5] = p.r[2].wrapping_add(0x00000010);
                p.r[3] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D1B4; return; }
                cur_pc = 0x8010D1A8;
            }
            0x8010D1A8 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[5]);
                p.cycles = cyc; p.pc = 0x8010D1D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d1b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D1B4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[31] = 0x8010D1C0;
                p.r[6] = 0x00000046;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8010D1C0 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x8010D1D4;
            }
            0x8010D1D4 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D8));
                                let b_taken = (p.r[9] as i32) <= 0;
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D4E8; return; }
                cur_pc = 0x8010D1E4;
            }
            0x8010D1E4 => {
                cyc += 2;
                p.r[18] = p.r[19];
                p.r[21] = p.r[22];
                cur_pc = 0x8010D1EC;
            }
            0x8010D1EC => {
                cyc += 2;
                p.r[31] = 0x8010D1F4;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010D1F4 => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010D200;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010D200 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D4D4; return; }
                cur_pc = 0x8010D214;
            }
            0x8010D214 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8010D24C } else { 0x8010D230 };
            }
            0x8010D230 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 398 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D4D4; return; }
                cur_pc = 0x8010D24C;
            }
            0x8010D24C => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D284 } else { 0x8010D280 };
            }
            0x8010D280 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010D284;
            }
            0x8010D284 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D294 } else { 0x8010D290 };
            }
            0x8010D290 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D294;
            }
            0x8010D294 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D2A4 } else { 0x8010D2A0 };
            }
            0x8010D2A0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D2A4;
            }
            0x8010D2A4 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010D2E0 } else { 0x8010D2B0 };
            }
            0x8010D2B0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D2CC } else { 0x8010D2C8 };
            }
            0x8010D2C8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D2CC;
            }
            0x8010D2CC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D398; return; }
                cur_pc = 0x8010D2D8;
            }
            0x8010D2D8 => {
                cyc += 2;
                cur_pc = 0x8010D308;
            }
            0x8010D2E0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D2FC } else { 0x8010D2F8 };
            }
            0x8010D2F8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D2FC;
            }
            0x8010D2FC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D398; return; }
                cur_pc = 0x8010D308;
            }
            0x8010D308 => {
                cyc += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010D338 } else { 0x8010D334 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d334(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D334 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D338;
            }
            0x8010D338 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D348 } else { 0x8010D344 };
            }
            0x8010D344 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D348;
            }
            0x8010D348 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010D364 } else { 0x8010D354 };
            }
            0x8010D354 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D374;
            }
            0x8010D364 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D374;
            }
            0x8010D374 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D380 } else { 0x8010D37C };
            }
            0x8010D37C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D380;
            }
            0x8010D380 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010D3D4 } else { 0x8010D390 };
            }
            0x8010D390 => {
                cyc += 2;
                cur_pc = 0x8010D4D4;
            }
            0x8010D398 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D3C4 } else { 0x8010D3C0 };
            }
            0x8010D3C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D3C4;
            }
            0x8010D3C4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010D4D4 } else { 0x8010D3D4 };
            }
            0x8010D3D4 => {
                cyc += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010D428;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010D428 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010D45C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x8010D45C => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000004;
                p.r[31] = 0x8010D470;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010D470 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000710));
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x000001B8);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010D494;
                p.w16(p.r[29].wrapping_add(0x000001B8), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x8010D494 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000001B8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFDFF);
                p.r[2] = if p.r[2] < 0x000003FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8010D4B0 } else { 0x8010D4AC };
            }
            0x8010D4AC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000BA), p.r[2] as u8);
                cur_pc = 0x8010D4B0;
            }
            0x8010D4B0 => {
                cyc += 4;
                p.r[4] = p.r[21];
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8010D4C0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8010D4C0 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000001;
                p.r[6] = p.r[16];
                p.r[31] = 0x8010D4D4;
                p.r[7] = 0x00000320;
                p.cycles = cyc; p.pc = 0x800E5F24; return;
            }
            0x8010D4D4 => {
                cyc += 5;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D8));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D1EC; return; }
                cur_pc = 0x8010D4E8;
            }
            0x8010D4E8 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001E0));
                                let b_taken = (p.r[9] as i32) <= 0;
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D808; return; }
                cur_pc = 0x8010D4F8;
            }
            0x8010D4F8 => {
                cyc += 2;
                p.r[18] = p.r[19];
                p.r[21] = p.r[22];
                p.cycles = cyc; p.pc = 0x8010D500; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d500(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D500 => {
                cyc += 2;
                p.r[31] = 0x8010D508;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010D508 => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010D514;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010D514 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D7F4; return; }
                cur_pc = 0x8010D528;
            }
            0x8010D528 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8010D560 } else { 0x8010D544 };
            }
            0x8010D544 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 396 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D7F4; return; }
                cur_pc = 0x8010D560;
            }
            0x8010D560 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D598 } else { 0x8010D594 };
            }
            0x8010D594 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010D598;
            }
            0x8010D598 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D5A8 } else { 0x8010D5A4 };
            }
            0x8010D5A4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D5A8;
            }
            0x8010D5A8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D5B8 } else { 0x8010D5B4 };
            }
            0x8010D5B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D5B8;
            }
            0x8010D5B8 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010D5F4 } else { 0x8010D5C4 };
            }
            0x8010D5C4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D5E0 } else { 0x8010D5DC };
            }
            0x8010D5DC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D5E0;
            }
            0x8010D5E0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D6AC; return; }
                cur_pc = 0x8010D5EC;
            }
            0x8010D5EC => {
                cyc += 2;
                cur_pc = 0x8010D61C;
            }
            0x8010D5F4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D610 } else { 0x8010D60C };
            }
            0x8010D60C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D610;
            }
            0x8010D610 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D6AC; return; }
                cur_pc = 0x8010D61C;
            }
            0x8010D61C => {
                cyc += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D64C } else { 0x8010D648 };
            }
            0x8010D648 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D64C;
            }
            0x8010D64C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D65C } else { 0x8010D658 };
            }
            0x8010D658 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D65C;
            }
            0x8010D65C => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010D678 } else { 0x8010D668 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d668(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D668 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D688;
            }
            0x8010D678 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D688;
            }
            0x8010D688 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D694 } else { 0x8010D690 };
            }
            0x8010D690 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D694;
            }
            0x8010D694 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010D6E8 } else { 0x8010D6A4 };
            }
            0x8010D6A4 => {
                cyc += 2;
                cur_pc = 0x8010D7F4;
            }
            0x8010D6AC => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D6D8 } else { 0x8010D6D4 };
            }
            0x8010D6D4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D6D8;
            }
            0x8010D6D8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010D7F4 } else { 0x8010D6E8 };
            }
            0x8010D6E8 => {
                cyc += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010D73C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010D73C => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010D770;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x8010D770 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000004;
                p.r[31] = 0x8010D784;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010D784 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x000001B8);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010D7A8;
                p.w16(p.r[29].wrapping_add(0x000001B8), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x8010D7A8 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x000001B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D7BC } else { 0x8010D7B8 };
            }
            0x8010D7B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D7BC;
            }
            0x8010D7BC => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDFF);
                p.r[2] = if p.r[2] < 0x000003FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8010D7D0 } else { 0x8010D7CC };
            }
            0x8010D7CC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000008A), p.r[2] as u8);
                cur_pc = 0x8010D7D0;
            }
            0x8010D7D0 => {
                cyc += 4;
                p.r[4] = p.r[21];
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8010D7E0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8010D7E0 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = p.r[16];
                p.r[31] = 0x8010D7F4;
                p.r[7] = 0x00000320;
                p.cycles = cyc; p.pc = 0x800E5F24; return;
            }
            0x8010D7F4 => {
                cyc += 5;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001E0));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D500; return; }
                cur_pc = 0x8010D808;
            }
            0x8010D808 => {
                cyc += 2;
                p.r[31] = 0x8010D810;
                p.r[20] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x8010D810 => {
                cyc += 2;
                p.r[17] = p.r[19];
                p.r[16] = p.r[2];
                cur_pc = 0x8010D818;
            }
            0x8010D818 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010D9E0; return; }
                cur_pc = 0x8010D830;
            }
            0x8010D830 => {
                cyc += 21;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0FC;
                p.r[2] = p.ram[0x33C3F];
                p.r[3] = p.ram[0x33C40];
                p.r[4] = p.ram[0x33C41];
                p.w32(p.r[29].wrapping_add(0x000001C0), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001C4), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001C8), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010D888 } else { 0x8010D884 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d884(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D884 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010D888;
            }
            0x8010D888 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D898 } else { 0x8010D894 };
            }
            0x8010D894 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D898;
            }
            0x8010D898 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D8A8 } else { 0x8010D8A4 };
            }
            0x8010D8A4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D8A8;
            }
            0x8010D8A8 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010D8E4 } else { 0x8010D8B4 };
            }
            0x8010D8B4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D8D0 } else { 0x8010D8CC };
            }
            0x8010D8CC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D8D0;
            }
            0x8010D8D0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D99C; return; }
                cur_pc = 0x8010D8DC;
            }
            0x8010D8DC => {
                cyc += 2;
                cur_pc = 0x8010D90C;
            }
            0x8010D8E4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D900 } else { 0x8010D8FC };
            }
            0x8010D8FC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D900;
            }
            0x8010D900 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010D99C; return; }
                cur_pc = 0x8010D90C;
            }
            0x8010D90C => {
                cyc += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D93C } else { 0x8010D938 };
            }
            0x8010D938 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010D93C;
            }
            0x8010D93C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D94C } else { 0x8010D948 };
            }
            0x8010D948 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D94C;
            }
            0x8010D94C => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010D968 } else { 0x8010D958 };
            }
            0x8010D958 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D978;
            }
            0x8010D968 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010D978;
            }
            0x8010D978 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D984 } else { 0x8010D980 };
            }
            0x8010D980 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D984;
            }
            0x8010D984 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x8010D9D8; return; }
                cur_pc = 0x8010D994;
            }
            0x8010D994 => {
                cyc += 2;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010D9E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d99c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010D99C => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010D9C8 } else { 0x8010D9C4 };
            }
            0x8010D9C4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010D9C8;
            }
            0x8010D9C8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x8010D9E0 } else { 0x8010D9D8 };
            }
            0x8010D9D8 => {
                cyc += 2;
                p.r[31] = 0x8010D9E0;
                p.r[5] = p.r[29].wrapping_add(0x000001C0);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x8010D9E0 => {
                cyc += 1;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = 0x8010D9E4;
            }
            0x8010D9E4 => {
                cyc += 3;
                p.r[2] = if (p.r[20] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x8010D818; return; }
                cur_pc = 0x8010D9F0;
            }
            0x8010D9F0 => {
                cyc += 4;
                p.r[3] = (p.r16(p.r[23]) as i16 as i32) as u32;
                p.r[2] = 0x00000064;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8010DA1C } else { 0x8010DA00 };
            }
            0x8010DA00 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180AF4;
                p.r[31] = 0x8010DA1C;
                p.r[5] = 0x00000064;
                p.cycles = cyc; p.pc = 0x80114C5C; return;
            }
            0x8010DA1C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010DA98 } else { 0x8010DA34 };
            }
            0x8010DA34 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010DB08 } else { 0x8010DA54 };
            }
            0x8010DA54 => {
                cyc += 15;
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_add(0x00000050);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010DA90;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010DA90 => {
                cyc += 2;
                cur_pc = 0x8010DB08;
            }
            0x8010DA98 => {
                cyc += 2;
                p.r[31] = 0x8010DAA0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8010DAA0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8010DAC4 } else { 0x8010DAA8 };
            }
            0x8010DAA8 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010DABC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8010DABC => {
                cyc += 2;
                cur_pc = 0x8010DAD8;
            }
            0x8010DAC4 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010DAD8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8010DAD8 => {
                cyc += 2;
                p.r[31] = 0x8010DAE0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8010DAE0 => {
                cyc += 2;
                p.r[31] = 0x8010DAE8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x8010DAE8 => {
                cyc += 8;
                p.r[4] = 0x00000012;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8010DB08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x800D33FC; return;
            }
            0x8010DB08 => {
                cyc += 12;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[23] = p.r[23].wrapping_add(0x00000030);
                p.r[9] = p.r[9].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[9]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[19] = p.r[19].wrapping_add(0x00000030);
                p.r[22] = p.r[22].wrapping_add(0x00000030);
                p.r[30] = p.r[30].wrapping_add(0x00000030);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x000001D0), p.r[9]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010CCC4; return; }
                cur_pc = 0x8010DB38;
            }
            0x8010DB38 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x000001E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010DB64; return; }
                cur_pc = 0x8010DB48;
            }
            0x8010DB48 => {
                cyc += 2;
                p.r[31] = 0x8010DB50;
                p.r[4] = 0x00000012;
                p.cycles = cyc; p.pc = 0x800D3638; return;
            }
            0x8010DB50 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010DB64 } else { 0x8010DB5C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010db5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010DB5C => {
                cyc += 2;
                p.r[31] = 0x8010DB64;
                p.r[4] = 0x00000012;
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x8010DB64 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000023C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000238));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000234));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000230));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000022C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000228));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[29] = p.r[29].wrapping_add(0x00000240);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010DB98 => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[7] = ((p.r[7] as i32) >> 4) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[7]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = p.r[6];
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[6] = ((p.r[8] as i32) >> 4) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[6]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[5] = ((p.r[3] as i32) >> 4) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.r[2] = p.r32(p.r[4]);
                                p.op_mult(p.r[2], p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                                                p.op_mult(p.r[2], p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[9] = p.lo;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[9]);
                p.op_mult(p.r[2], p.r[7]);
                p.r[7] = p.lo;
                p.r[3] = 0x68DB0000;
                cur_pc = 0x8010DC58;
            }
            0x8010DC58 => {
                cyc += 44;
                p.r[3] = p.r[3] | 0x8BAD;
                p.op_mult(p.r[7], p.r[3]);
                p.r[8] = p.hi;
                                                p.op_mult(p.r[2], p.r[6]);
                p.r[6] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[6], p.r[3]);
                p.r[11] = p.hi;
                                                p.op_mult(p.r[2], p.r[3]);
                p.r[7] = ((p.r[7] as i32) >> 31) as u32;
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.r[3] = ((p.r[8] as i32) >> 12) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[5] = ((p.r[11] as i32) >> 12) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[5]);
                p.r[9] = p.hi;
                p.r[6] = ((p.r[9] as i32) >> 12) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[7] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[5] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[6] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                cur_pc = if b_taken { 0x8010DD0C } else { 0x8010DD08 };
            }
            0x8010DD08 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8010DD0C;
            }
            0x8010DD0C => {
                cyc += 3;
                p.r[4] = p.r[7];
                p.r[31] = 0x8010DD18;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010DD18 => {
                cyc += 6;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010DD30 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184A80;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = 0x80184A7C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0x80184A78;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                cur_pc = 0x8010DD64;
            }
            0x8010DD64 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[18]) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x8010DE14 } else { 0x8010DD74 };
            }
            0x8010DD74 => {
                cyc += 8;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004A78), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[18]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010DDB8 } else { 0x8010DD94 };
            }
            0x8010DD94 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00004A7A)) as i16 as i32) as u32;
                p.r[31] = 0x8010DDB4;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010DDB4 => {
                cyc += 1;
                p.w8(p.r[2].wrapping_add(0x000000AA), 0u32 as u8);
                cur_pc = 0x8010DDB8;
            }
            0x8010DDB8 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[19]);
                p.r[6] = 0x0000000C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010DDD0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010DDD0 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[16]);
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[19]);
                p.r[6] = 0x00000008;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8010DE00;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010DE00 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16]);
                                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                p.r[31] = 0x8010DE14;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010DE14 => {
                cyc += 7;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8010DD64 } else { 0x8010DE30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010DE30 => {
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
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010de54(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010DE54 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8010DE74;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010DE74 => {
                cyc += 3;
                p.r[20] = p.r[2];
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E01C; return; }
                cur_pc = 0x8010DE80;
            }
            0x8010DE80 => {
                cyc += 2;
                p.r[31] = 0x8010DE88;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010DE88 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x8010DE94;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010DE94 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000007CC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E00C; return; }
                cur_pc = 0x8010DEA8;
            }
            0x8010DEA8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0x00000078;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8010DEE0 } else { 0x8010DEC0 };
            }
            0x8010DEC0 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000014;
                p.r[31] = 0x8010DED4;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x80148740; return;
            }
            0x8010DED4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x8010DEE0;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x8010DEE0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0x0000005F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8010DEFC } else { 0x8010DEF8 };
            }
            0x8010DEF8 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x8010DEFC;
            }
            0x8010DEFC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0x00000019;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8010DF38 } else { 0x8010DF14 };
            }
            0x8010DF14 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010DF24;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x80148868; return;
            }
            0x8010DF24 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x8010DF30;
                p.cycles = cyc; p.pc = 0x80114E10; return;
            }
            0x8010DF30 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x8010DF38;
            }
            0x8010DF38 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x000007FC), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 95 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010DF84 } else { 0x8010DF68 };
            }
            0x8010DF68 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 26 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010DFF4; return; }
                cur_pc = 0x8010DF84;
            }
            0x8010DF84 => {
                cyc += 6;
                p.r[16] = p.r[16].wrapping_add(0x000000A8);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000333;
                p.r[6] = 0x00000333;
                p.r[31] = 0x8010DF9C;
                p.r[7] = 0x00000333;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8010DF9C => {
                cyc += 2;
                p.r[31] = 0x8010DFA4;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8010DFA4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8010DFBC } else { 0x8010DFAC };
            }
            0x8010DFAC => {
                cyc += 2;
                p.r[31] = 0x8010DFB4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8010DFB4 => {
                cyc += 2;
                cur_pc = 0x8010DFC4;
            }
            0x8010DFBC => {
                cyc += 2;
                p.r[31] = 0x8010DFC4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8010DFC4 => {
                cyc += 2;
                p.r[31] = 0x8010DFCC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8010DFCC => {
                cyc += 2;
                p.r[31] = 0x8010DFD4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010dfd4(p: &mut Psx) {
    match p.pc {
            0x8010DFD4 => {
                p.cycles += 5;
                p.r[4] = 0x00000016;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x8010DFE8;
                p.r[7] = 0x00000063;
                p.pc = 0x800D3334; return;
            }
            0x8010DFE8 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8010DFF4;
                p.r[5] = 0x00000001;
                p.pc = 0x80111384; return;
            }
            0x8010DFF4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8010E00C } else { 0x8010E008 }; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

