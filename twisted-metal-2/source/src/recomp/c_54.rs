// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801249F8 {
        if v_pc >= 0x801240B8 && v_pc <= 0x801241C4 { f_801240b8(p); return; }
        if v_pc >= 0x801241D8 && v_pc <= 0x80124344 { f_801241d8(p); return; }
        if v_pc >= 0x80124358 && v_pc <= 0x8012443C { f_80124358(p); return; }
        if v_pc >= 0x80124448 && v_pc <= 0x801244F0 { f_80124448(p); return; }
        if v_pc >= 0x801244F8 && v_pc <= 0x80124644 { f_801244f8(p); return; }
        if v_pc >= 0x80124650 && v_pc <= 0x80124778 { f_80124650(p); return; }
        if v_pc >= 0x80124784 && v_pc <= 0x801248D8 { f_80124784(p); return; }
        if v_pc >= 0x801248EC && v_pc <= 0x801249F4 { f_801248ec(p); return; }
    } else {
        if v_pc >= 0x801249F8 && v_pc <= 0x80124BF4 { f_801249f8(p); return; }
        if v_pc >= 0x80124C00 && v_pc <= 0x80124DFC { f_80124c00(p); return; }
        if v_pc >= 0x80124E00 && v_pc <= 0x80124FF4 { f_80124e00(p); return; }
        if v_pc >= 0x80124FFC && v_pc <= 0x8012510C { f_80124ffc(p); return; }
        if v_pc >= 0x80125110 && v_pc <= 0x801252B8 { f_80125110(p); return; }
        if v_pc >= 0x801252C0 && v_pc <= 0x801253F0 { f_801252c0(p); return; }
        if v_pc >= 0x801253FC && v_pc <= 0x80125550 { f_801253fc(p); return; }
        if v_pc >= 0x80125574 && v_pc <= 0x801256C8 { f_80125574(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801240b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801240B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC1D;
                p.pc = if b_taken { 0x801240D8 } else { 0x801240C0 };
            }
            0x801240C0 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0xC1F;
                p.pc = if b_taken { 0x80124344 } else { 0x801240C8 };
                if b_taken { return; }
            }
            0x801240C8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x8012417C } else { 0x801240D0 };
            }
            0x801240D0 => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x801240D8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFA0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0xFA5;
                p.pc = if b_taken { 0x80124280 } else { 0x801240E4 };
                if b_taken { return; }
            }
            0x801240E4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801242A8 } else { 0x801240EC };
                if b_taken { return; }
            }
            0x801240EC => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x801240F4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124108 };
                if b_taken { return; }
            }
            0x80124108 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000690), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124114 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124128 };
                if b_taken { return; }
            }
            0x80124128 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000694), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124134 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124148 };
                if b_taken { return; }
            }
            0x80124148 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF664);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
                return;
            }
            0x8012415C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124170 };
                if b_taken { return; }
            }
            0x80124170 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000698), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x8012417C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124190 };
                if b_taken { return; }
            }
            0x80124190 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000069C), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x8012419C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x801241B0 };
                if b_taken { return; }
            }
            0x801241B0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF680);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
                return;
            }
            0x801241C4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x801241D8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801241d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801241D8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF694);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
            }
            0x801241EC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124200 };
                if b_taken { return; }
            }
            0x80124200 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF6A8);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
            }
            0x80124214 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124228 };
                if b_taken { return; }
            }
            0x80124228 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006A0), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124234 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124248 };
                if b_taken { return; }
            }
            0x80124248 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006B4));
                                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012437C } else { 0x8012425C };
                if b_taken { return; }
            }
            0x8012425C => {
                p.cycles += 9;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF784);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[5] as u16);
                p.w32(p.r[28].wrapping_add(0x000006B4), p.r[2]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124280 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124294 };
                if b_taken { return; }
            }
            0x80124294 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF914);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
            }
            0x801242A8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x801242BC };
                if b_taken { return; }
            }
            0x801242BC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF928);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
            }
            0x801242D0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x801242E4 };
                if b_taken { return; }
            }
            0x801242E4 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF93C);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x801242F4;
            }
            0x801242F4 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124304 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124318 };
                if b_taken { return; }
            }
            0x80124318 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006A4), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124324 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124338 };
                if b_taken { return; }
            }
            0x80124338 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006A8), p.r[4]);
                p.pc = 0x8012437C;
                return;
            }
            0x80124344 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124358 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124358(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124358 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006AC), p.r[4]);
                p.pc = 0x8012437C;
            }
            0x80124364 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012437C } else { 0x80124378 };
            }
            0x80124378 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000006B0), p.r[4]);
                p.pc = 0x8012437C;
            }
            0x8012437C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124384 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x801243F8 } else { 0x801243AC };
            }
            0x801243AC => {
                p.cycles += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFA);
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFF9);
                p.pc = if b_taken { 0x801243CC } else { 0x801243BC };
            }
            0x801243BC => {
                p.cycles += 4;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF5E4);
                p.r[2] = ((p.r[16] as i32) >> 4) as u32;
                p.pc = 0x801243E4;
            }
            0x801243CC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2B1;
                p.pc = if b_taken { 0x801243FC } else { 0x801243D8 };
            }
            0x801243D8 => {
                p.cycles += 3;
                p.r[2] = ((p.r[16] as i32) >> 4) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF624);
                p.pc = 0x801243E4;
            }
            0x801243E4 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x801243F8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151F14;
                return;
            }
            0x801243F8 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2B1;
                p.pc = 0x801243FC;
            }
            0x801243FC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 690 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124558 } else { 0x80124404 };
                if b_taken { return; }
            }
            0x80124404 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 518 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124484 } else { 0x8012440C };
                if b_taken { return; }
            }
            0x8012440C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 516 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012443C } else { 0x80124414 };
            }
            0x80124414 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 500 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012453C } else { 0x8012441C };
                if b_taken { return; }
            }
            0x8012441C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 511 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124668 } else { 0x80124424 };
                if b_taken { return; }
            }
            0x80124424 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x202;
                p.pc = if b_taken { 0x801245CC } else { 0x8012442C };
                if b_taken { return; }
            }
            0x8012442C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x8012453C } else { 0x80124434 };
                if b_taken { return; }
            }
            0x80124434 => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x8012443C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x29D;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 670 { 1 } else { 0 };
                p.pc = if b_taken { 0x801245C0 } else { 0x80124448 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124448 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 521 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124468 } else { 0x80124450 };
            }
            0x80124450 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 519 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124668 } else { 0x80124458 };
                if b_taken { return; }
            }
            0x80124458 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801245CC } else { 0x80124460 };
                if b_taken { return; }
            }
            0x80124460 => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x80124468 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2AC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2AE;
                p.pc = if b_taken { 0x80124570 } else { 0x80124474 };
                if b_taken { return; }
            }
            0x80124474 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18] << 2;
                p.pc = if b_taken { 0x801245A8 } else { 0x8012447C };
                if b_taken { return; }
            }
            0x8012447C => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x80124484 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xBBD;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3006 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124644 } else { 0x80124490 };
                if b_taken { return; }
            }
            0x80124490 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x915;
                p.pc = if b_taken { 0x801244DC } else { 0x80124498 };
            }
            0x80124498 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2326 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124530 } else { 0x801244A0 };
                if b_taken { return; }
            }
            0x801244A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2B3;
                p.pc = if b_taken { 0x801244C0 } else { 0x801244A8 };
            }
            0x801244A8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x914;
                p.pc = if b_taken { 0x8012458C } else { 0x801244B0 };
                if b_taken { return; }
            }
            0x801244B0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x80124524 } else { 0x801244B8 };
                if b_taken { return; }
            }
            0x801244B8 => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x801244C0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xBBB;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xBBC;
                p.pc = if b_taken { 0x8012461C } else { 0x801244CC };
                if b_taken { return; }
            }
            0x801244CC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x80124638 } else { 0x801244D4 };
                if b_taken { return; }
            }
            0x801244D4 => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x801244DC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC80;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3201 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012465C } else { 0x801244E8 };
                if b_taken { return; }
            }
            0x801244E8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC1D;
                p.pc = if b_taken { 0x80124508 } else { 0x801244F0 };
                if b_taken { return; }
            }
            0x801244F0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xC1F;
                p.pc = if b_taken { 0x80124650 } else { 0x801244F8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801244f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801244F8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x80124564 } else { 0x80124500 };
            }
            0x80124500 => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x80124508 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFA0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xFA5;
                p.pc = if b_taken { 0x801245E8 } else { 0x80124514 };
            }
            0x80124514 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18] << 2;
                p.pc = if b_taken { 0x80124604 } else { 0x8012451C };
            }
            0x8012451C => {
                p.cycles += 2;
                p.pc = 0x80124668;
                return;
            }
            0x80124524 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000690));
                p.pc = 0x80124660;
                return;
            }
            0x80124530 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000694));
                p.pc = 0x80124660;
                return;
            }
            0x8012453C => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF664);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x80124558 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000698));
                p.pc = 0x80124660;
                return;
            }
            0x80124564 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000069C));
                p.pc = 0x80124660;
                return;
            }
            0x80124570 => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF680);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x8012458C => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF694);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x801245A8 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF6A8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x801245C0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A0));
                p.pc = 0x80124660;
                return;
            }
            0x801245CC => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF784);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x801245E8 => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF914);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x80124604 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF928);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x8012461C => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF93C);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80124660;
                return;
            }
            0x80124638 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A4));
                p.pc = 0x80124660;
                return;
            }
            0x80124644 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A8));
                p.pc = 0x80124660;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124650(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124650 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006AC));
                p.pc = 0x80124660;
            }
            0x8012465C => {
                p.cycles += 1;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006B0));
                p.pc = 0x80124660;
            }
            0x80124660 => {
                p.cycles += 2;
                p.r[31] = 0x80124668;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151F14;
                return;
            }
            0x80124668 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124684 => {
                p.cycles += 9;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF6A8);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801246A8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000011C));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80124710 } else { 0x801246B8 };
            }
            0x801246B8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80124710 } else { 0x801246CC };
            }
            0x801246CC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000018));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80124710 } else { 0x801246DC };
            }
            0x801246DC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = ((p.r[5] as i32) >> 4) as u32;
                p.pc = if b_taken { 0x80124710 } else { 0x801246F0 };
            }
            0x801246F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80124710 } else { 0x801246FC };
            }
            0x801246FC => {
                p.cycles += 5;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4E4);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x80124710;
            }
            0x80124710 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124718 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80124728 } else { 0x80124724 };
            }
            0x80124724 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80124728;
            }
            0x80124728 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[3] = ((p.r[4] as i32) >> 4) as u32;
                p.pc = if b_taken { 0x80124734 } else { 0x80124730 };
            }
            0x80124730 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80124734;
            }
            0x80124734 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] << 2;
                p.pc = if b_taken { 0x80124784 } else { 0x80124740 };
                if b_taken { return; }
            }
            0x80124740 => {
                p.cycles += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF4E4);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80124784 } else { 0x8012475C };
                if b_taken { return; }
            }
            0x8012475C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[5] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80124784 } else { 0x80124778 };
                if b_taken { return; }
            }
            0x80124778 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w8(p.r[2].wrapping_add(0x00000007), p.r[5] as u8);
                p.pc = 0x80124784;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124784(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124784 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012478C => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801247F8 } else { 0x80124794 };
            }
            0x80124794 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801247F8 } else { 0x801247A8 };
            }
            0x801247A8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[5] = p.r[2] >> 4;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801247F8 } else { 0x801247C0 };
            }
            0x801247C0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[6] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 1;
                p.pc = if b_taken { 0x801247F8 } else { 0x801247D8 };
            }
            0x801247D8 => {
                p.cycles += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF524);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x801247F8;
            }
            0x801247F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124800 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x801248C0 } else { 0x8012480C };
            }
            0x8012480C => {
                p.cycles += 6;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF524);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80124824;
            }
            0x80124824 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000000));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801248B0 } else { 0x80124834 };
            }
            0x80124834 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80124880 } else { 0x8012483C };
            }
            0x8012483C => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801248B0 } else { 0x80124868 };
            }
            0x80124868 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.pc = 0x801248B4;
            }
            0x80124880 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801248B0 } else { 0x801248AC };
            }
            0x801248AC => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x801248B0;
            }
            0x801248B0 => {
                p.cycles += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.pc = 0x801248B4;
            }
            0x801248B4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[7] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124824 } else { 0x801248C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801248C0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801248C8 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFE6F);
                p.r[5] = if p.r[5] < 0x0000001E { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80124934 } else { 0x801248D8 };
                if b_taken { return; }
            }
            0x801248D8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801248F8 } else { 0x801248EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801248ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801248EC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000016)) as u32;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x80124918;
            }
            0x801248F8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80124934 } else { 0x8012490C };
            }
            0x8012490C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x80124918;
            }
            0x80124918 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80124934 } else { 0x80124924 };
            }
            0x80124924 => {
                p.cycles += 4;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF6BC);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80124934;
            }
            0x80124934 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012493C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFE6F);
                p.r[4] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801249C8 } else { 0x80124950 };
            }
            0x80124950 => {
                p.cycles += 11;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF6BC);
                p.r[2] = p.r[5] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124998 } else { 0x8012497C };
            }
            0x8012497C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801249C8 } else { 0x80124984 };
            }
            0x80124984 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[31] = 0x80124990;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801249D8;
                return;
            }
            0x80124990 => {
                p.cycles += 2;
                p.pc = 0x801249C8;
            }
            0x80124998 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                p.pc = if b_taken { 0x801249C8 } else { 0x801249B4 };
            }
            0x801249B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801249C8 } else { 0x801249BC };
            }
            0x801249BC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[31] = 0x801249C8;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801249EC;
                return;
            }
            0x801249C8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801249D8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801249E4 } else { 0x801249E0 };
            }
            0x801249E0 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000014), p.r[5] as u8);
                p.pc = 0x801249E4;
            }
            0x801249E4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801249EC => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801249F8 } else { 0x801249F4 };
                if b_taken { return; }
            }
            0x801249F4 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000012), p.r[5] as u8);
                p.pc = 0x801249F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801249f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801249F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124A00 => {
                p.cycles += 9;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[9] = 0x80190000;
                p.r[9] = p.r[9].wrapping_add(0xFFFFF524);
                p.r[8] = 0x80190000;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF624);
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF5E4);
                p.r[6] = 0x80190000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF4E4);
                p.pc = 0x80124A24;
            }
            0x80124A24 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[9].wrapping_add(0u32);
                p.w32(p.r[6].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[7].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80124A38;
            }
            0x80124A38 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124A38 } else { 0x80124A4C };
                if p.cycles >= p.next_event { return; }
            }
            0x80124A4C => {
                p.cycles += 7;
                p.r[9] = p.r[9].wrapping_add(0x0000000C);
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124A24 } else { 0x80124A68 };
                if p.cycles >= p.next_event { return; }
            }
            0x80124A68 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000001D8), 0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF6BC);
                p.pc = 0x80124A78;
            }
            0x80124A78 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124A78 } else { 0x80124A8C };
                if p.cycles >= p.next_event { return; }
            }
            0x80124A8C => {
                p.cycles += 5;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF84C);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF784);
                p.pc = 0x80124AA0;
            }
            0x80124AA0 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124AA0 } else { 0x80124ABC };
                if p.cycles >= p.next_event { return; }
            }
            0x80124ABC => {
                p.cycles += 13;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[9] = 0x80190000;
                p.r[9] = p.r[9].wrapping_add(0xFFFFF6A8);
                p.r[8] = 0x80190000;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF694);
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF680);
                p.r[6] = 0x80190000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF93C);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF928);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF914);
                p.pc = 0x80124AF0;
            }
            0x80124AF0 => {
                p.cycles += 15;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[6].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[7].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000000), 0u32);
                p.r[9] = p.r[9].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124AF0 } else { 0x80124B2C };
                if p.cycles >= p.next_event { return; }
            }
            0x80124B2C => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x0000069C), 0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF664);
                p.pc = 0x80124B3C;
            }
            0x80124B3C => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124B3C } else { 0x80124B50 };
                if p.cycles >= p.next_event { return; }
            }
            0x80124B50 => {
                p.cycles += 12;
                p.w32(p.r[28].wrapping_add(0x000006A4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006A8), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000698), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B0), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000790), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001168), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B8), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124B80 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF5E4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF950);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80124BAC;
            }
            0x80124BAC => {
                p.cycles += 2;
                p.r[31] = 0x80124BB4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80151F14;
                return;
            }
            0x80124BB4 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000108);
                p.r[31] = 0x80124BCC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80151F14;
                return;
            }
            0x80124BCC => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80124BAC } else { 0x80124BD8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80124BD8 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124BF4 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000001D8), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124c00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124C00 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80124C30 } else { 0x80124C14 };
            }
            0x80124C14 => {
                p.cycles += 7;
                p.r[4] = p.r[3] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF950);
                p.r[31] = 0x80124C30;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x80151F14;
                return;
            }
            0x80124C30 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124C40 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = ((p.r[4] as i32) >> 4) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124C70 };
                if b_taken { return; }
            }
            0x80124C70 => {
                p.cycles += 3;
                p.r[2] = if (p.r[19] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124C7C };
                if b_taken { return; }
            }
            0x80124C7C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000001D8));
                                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[19] << 5;
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124C8C };
                if b_taken { return; }
            }
            0x80124C8C => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[17] = p.r[2] << 3;
                p.r[22] = 0x80190000;
                p.r[22] = p.r[22].wrapping_add(0xFFFFF950);
                p.r[20] = p.r[17].wrapping_add(p.r[22]);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.r[31] = 0x80124CB0;
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x8015465C;
                return;
            }
            0x80124CB0 => {
                p.cycles += 9;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000014));
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x80124DA4 } else { 0x80124CD4 };
            }
            0x80124CD4 => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[6];
                p.pc = if b_taken { 0x80124CF4 } else { 0x80124CF0 };
            }
            0x80124CF0 => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80124CF4;
            }
            0x80124CF4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80124DA4 } else { 0x80124D04 };
            }
            0x80124D04 => {
                p.cycles += 6;
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[16] = p.r[22].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80124DA4 } else { 0x80124D1C };
            }
            0x80124D1C => {
                p.cycles += 5;
                p.r[16] = p.r[17].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80124D30;
                p.r[6] = 0u32 | 0x9;
                p.pc = 0x8015465C;
                return;
            }
            0x80124D30 => {
                p.cycles += 12;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[20]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80124D8C } else { 0x80124D60 };
            }
            0x80124D60 => {
                p.cycles += 2;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80124D68;
            }
            0x80124D68 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124D68 } else { 0x80124D8C };
                if p.cycles >= p.next_event { return; }
            }
            0x80124D8C => {
                p.cycles += 6;
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFF964), p.r[17]);
                p.pc = 0x80124DA4;
            }
            0x80124DA4 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000018));
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[20] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w32(p.r[1].wrapping_add(0xFFFFF968), p.r[3]);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x0000001C));
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124DE0 };
                if b_taken { return; }
            }
            0x80124DE0 => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[6];
                p.pc = if b_taken { 0x80124E00 } else { 0x80124DFC };
                if b_taken { return; }
            }
            0x80124DFC => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80124E00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124e00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124E00 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124E10 };
            }
            0x80124E10 => {
                p.cycles += 6;
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80124EB0 } else { 0x80124E28 };
            }
            0x80124E28 => {
                p.cycles += 6;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF9E4);
                p.r[17] = p.r[20].wrapping_add(p.r[16]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80124E40;
                p.r[6] = 0u32 | 0x9;
                p.pc = 0x8015465C;
                return;
            }
            0x80124E40 => {
                p.cycles += 11;
                p.w8(p.r[17].wrapping_add(0x00000013), 0u32 as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFF6C);
                p.r[16] = p.r[20].wrapping_add(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[16]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80124E98 } else { 0x80124E6C };
            }
            0x80124E6C => {
                p.cycles += 2;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80124E74;
            }
            0x80124E74 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80124E74 } else { 0x80124E98 };
                if p.cycles >= p.next_event { return; }
            }
            0x80124E98 => {
                p.cycles += 6;
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFF96C), p.r[17]);
                p.pc = 0x80124EB0;
            }
            0x80124EB0 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124EDC => {
                p.cycles += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF784);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124EF8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32 | 0x3D4;
                p.pc = 0x80124F08;
            }
            0x80124F08 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000009D4), p.r[3] as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFEC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80124F08 } else { 0x80124F20 };
                if p.cycles >= p.next_event { return; }
            }
            0x80124F20 => {
                p.cycles += 2;
                p.r[31] = 0x80124F28;
                p.pc = 0x80125844;
                return;
            }
            0x80124F28 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80124F38 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80124F5C;
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801250DC;
                return;
            }
            0x80124F5C => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80124F84 } else { 0x80124F68 };
            }
            0x80124F68 => {
                p.cycles += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF4E8);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80124F7C;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x80124F7C => {
                p.cycles += 2;
                p.pc = 0x801250B0;
                return;
            }
            0x80124F84 => {
                p.cycles += 22;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000009D0);
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[17] as u16);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[18] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[17].wrapping_add(0xFFFFFE0C);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000006), 0u32 as u8);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = if p.r[4] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x801250B0 } else { 0x80124FDC };
                if b_taken { return; }
            }
            0x80124FDC => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF518));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80124FF4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8012506C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124ffc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124FFC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x8012506C;
            }
            0x80125004 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x8012506C;
            }
            0x8012500C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x8012506C;
            }
            0x80125014 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0xC;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1FC;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32 | 0x207;
                p.pc = if b_taken { 0x80125038 } else { 0x80125030 };
            }
            0x80125030 => {
                p.cycles += 2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBA), p.r[18] as u16);
                p.pc = 0x80125038;
            }
            0x80125038 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32 | 0x1FD;
                p.pc = if b_taken { 0x80125048 } else { 0x80125040 };
            }
            0x80125040 => {
                p.cycles += 2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DE6), p.r[18] as u16);
                p.pc = 0x80125048;
            }
            0x80125048 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.pc = if b_taken { 0x801250B0 } else { 0x80125050 };
            }
            0x80125050 => {
                p.cycles += 4;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DE8), p.r[18] as u16);
                p.pc = 0x801250B0;
            }
            0x80125060 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x8012506C;
            }
            0x80125068 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x12;
                p.pc = 0x8012506C;
            }
            0x8012506C => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.pc = 0x801250B0;
            }
            0x80125080 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.w32(p.r[28].wrapping_add(0x000001DC), p.r[5]);
                p.pc = 0x801250B0;
            }
            0x8012509C => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.w32(p.r[28].wrapping_add(0x000001E0), p.r[5]);
                p.pc = 0x801250B0;
            }
            0x801250B0 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801250CC => {
                p.cycles += 4;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x000009D0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801250DC => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801250E4;
            }
            0x801250E4 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000009D4)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80125110 } else { 0x801250FC };
                if b_taken { return; }
            }
            0x801250FC => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x801250E4 } else { 0x8012510C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012510C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80125110;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125110(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125110 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80125118 => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000BC0);
                p.r[2] = p.op_lwl(p.r[5].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[5].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[29].wrapping_add(0x0000002B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.op_swl(p.r[29].wrapping_add(0x0000002F), p.r[3]);
                p.op_swr(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000009D0);
                p.pc = 0x80125170;
            }
            0x80125170 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[7];
                p.pc = if b_taken { 0x801251B8 } else { 0x80125188 };
            }
            0x80125188 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                p.pc = if b_taken { 0x801251B8 } else { 0x801251A0 };
            }
            0x801251A0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801251B8 } else { 0x801251B4 };
            }
            0x801251B4 => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801251B8;
            }
            0x801251B8 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x80125170 } else { 0x801251C8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801251C8 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80125208 } else { 0x801251D0 };
            }
            0x801251D0 => {
                p.cycles += 14;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000009D0);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80125210 } else { 0x80125208 };
            }
            0x80125208 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80125824;
                return;
            }
            0x80125210 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80125248 } else { 0x80125220 };
            }
            0x80125220 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125240;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80125240 => {
                p.cycles += 2;
                p.pc = 0x80125268;
            }
            0x80125248 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125268;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8012493C;
                return;
            }
            0x80125268 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE0C);
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[3] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80125820 } else { 0x80125288 };
                if b_taken { return; }
            }
            0x80125288 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF570));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801252A0 => {
                p.cycles += 2;
                p.r[31] = 0x801252A8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801252A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801252C0 } else { 0x801252B0 };
                if b_taken { return; }
            }
            0x801252B0 => {
                p.cycles += 2;
                p.r[31] = 0x801252B8;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x800D3550;
                return;
            }
            0x801252B8 => {
                p.cycles += 2;
                p.pc = 0x801252CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801252c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801252C0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[31] = 0x801252CC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801252CC => {
                p.cycles += 2;
                p.r[31] = 0x801252D4;
                p.r[18] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x800D3590;
                return;
            }
            0x801252D4 => {
                p.cycles += 2;
                p.r[31] = 0x801252DC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801252DC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1E;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801252F0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801252F0 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801252FC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801123E4;
                return;
            }
            0x801252FC => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80125310;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80124EDC;
                return;
            }
            0x80125310 => {
                p.cycles += 6;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125364 } else { 0x80125328 };
            }
            0x80125328 => {
                p.cycles += 14;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80125360;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.pc = 0x8014B820;
                return;
            }
            0x80125360 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125364;
            }
            0x80125364 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x80125370 => {
                p.cycles += 4;
                p.r[16] = p.r[17].wrapping_add(0x00000008);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80125380;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111538;
                return;
            }
            0x80125380 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012538C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112100;
                return;
            }
            0x8012538C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x2;
                p.r[31] = 0x80125398;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80112C90;
                return;
            }
            0x80125398 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x801253A0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x801253B4;
            }
            0x801253B4 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x332;
                p.r[6] = 0u32 | 0x332;
                p.r[31] = 0x801253C4;
                p.r[7] = 0u32 | 0x332;
                p.pc = 0x8010BDE8;
                return;
            }
            0x801253C4 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x801253D4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111538;
                return;
            }
            0x801253D4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801253E0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112100;
                return;
            }
            0x801253E0 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x801253F0;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x80112C90;
                return;
            }
            0x801253F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801253B4 } else { 0x801253FC };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801253fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801253FC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x80125404 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x80125418;
            }
            0x80125418 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x332;
                p.r[6] = 0u32 | 0x332;
                p.r[31] = 0x80125428;
                p.r[7] = 0u32 | 0x332;
                p.pc = 0x8010BDE8;
                return;
            }
            0x80125428 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x80125438;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111538;
                return;
            }
            0x80125438 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x80125444;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112100;
                return;
            }
            0x80125444 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x80125454;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x80112C90;
                return;
            }
            0x80125454 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80125418 } else { 0x80125460 };
                if p.cycles >= p.next_event { return; }
            }
            0x80125460 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x80125468 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80125478;
            }
            0x80125478 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[5] = 0u32 | 0x199;
                p.r[6] = 0u32 | 0x199;
                p.r[31] = 0x8012548C;
                p.r[7] = 0u32 | 0x199;
                p.pc = 0x8010BDE8;
                return;
            }
            0x8012548C => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x8012549C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x8012549C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801254A8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x801254A8 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x801254B8;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x80112C90;
                return;
            }
            0x801254B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80125478 } else { 0x801254C4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801254C4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1FC;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80125520 } else { 0x801254DC };
            }
            0x801254DC => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00000DB8);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125520 } else { 0x801254F4 };
            }
            0x801254F4 => {
                p.cycles += 11;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBC), 0u32 as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125520;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80125520 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x207;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80125574 } else { 0x80125538 };
                if b_taken { return; }
            }
            0x80125538 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00000DE4);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125574 } else { 0x80125550 };
                if b_taken { return; }
            }
            0x80125550 => {
                p.cycles += 9;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125574;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125574(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125574 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1FD;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x100;
                p.pc = if b_taken { 0x801255C8 } else { 0x8012558C };
            }
            0x8012558C => {
                p.cycles += 6;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00000DE4);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801255C8 } else { 0x801255A4 };
            }
            0x801255A4 => {
                p.cycles += 9;
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801255C8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x801255C8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1FE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125824 } else { 0x801255E0 };
                if b_taken { return; }
            }
            0x801255E0 => {
                p.cycles += 4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[19] = 0x80190000;
                p.r[19] = p.r[19].wrapping_add(0x00000DFC);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801255F0;
            }
            0x801255F0 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80125688 } else { 0x80125610 };
            }
            0x80125610 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[19].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80125688 } else { 0x80125620 };
            }
            0x80125620 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00000DFD)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125688 } else { 0x80125638 };
            }
            0x80125638 => {
                p.cycles += 9;
                p.w8(p.r[19].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012565C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x8012565C => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80125674 } else { 0x80125664 };
            }
            0x80125664 => {
                p.cycles += 2;
                p.r[31] = 0x8012566C;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x800F20C8;
                return;
            }
            0x8012566C => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x80125680;
            }
            0x80125674 => {
                p.cycles += 2;
                p.r[31] = 0x8012567C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F20C8;
                return;
            }
            0x8012567C => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x5;
                p.pc = 0x80125680;
            }
            0x80125680 => {
                p.cycles += 2;
                p.r[31] = 0x80125688;
                p.pc = 0x800F20C8;
                return;
            }
            0x80125688 => {
                p.cycles += 5;
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.pc = if b_taken { 0x801255F0 } else { 0x8012569C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012569C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x801256A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000110);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801256B4;
            }
            0x801256B4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[5] = 0u32 | 0xCC;
                p.r[6] = 0u32 | 0xCC;
                p.r[31] = 0x801256C8;
                p.r[7] = 0u32 | 0xCC;
                p.pc = 0x8010BDE8;
                return;
            }
            0x801256C8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[31] = 0x801256D4;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

