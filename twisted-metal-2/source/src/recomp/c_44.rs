// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80124D8C {
        if v_pc < 0x801244D4 {
            if v_pc >= 0x80124004 && v_pc <= 0x801240D0 { f_80124004(p); return; }
            if v_pc >= 0x801240D8 && v_pc <= 0x8012425C { f_801240d8(p); return; }
            if v_pc >= 0x80124280 && v_pc <= 0x801243FC { f_80124280(p); return; }
            if v_pc >= 0x80124404 && v_pc <= 0x801244CC { f_80124404(p); return; }
        } else {
            if v_pc >= 0x801244D4 && v_pc <= 0x80124644 { f_801244d4(p); return; }
            if v_pc >= 0x80124650 && v_pc <= 0x801247A8 { f_80124650(p); return; }
            if v_pc >= 0x801247C0 && v_pc <= 0x80124950 { f_801247c0(p); return; }
            if v_pc >= 0x8012497C && v_pc <= 0x80124B2C { f_8012497c(p); return; }
            if v_pc >= 0x80124B3C && v_pc <= 0x80124D68 { f_80124b3c(p); return; }
        }
    } else {
        if v_pc < 0x801254A8 {
            if v_pc >= 0x80124D8C && v_pc <= 0x80124FF4 { f_80124d8c(p); return; }
            if v_pc >= 0x80124FFC && v_pc <= 0x80125188 { f_80124ffc(p); return; }
            if v_pc >= 0x801251A0 && v_pc <= 0x80125328 { f_801251a0(p); return; }
            if v_pc >= 0x80125360 && v_pc <= 0x8012549C { f_80125360(p); return; }
        } else {
            if v_pc >= 0x801254A8 && v_pc <= 0x80125688 { f_801254a8(p); return; }
            if v_pc >= 0x8012569C && v_pc <= 0x801257F0 { f_8012569c(p); return; }
            if v_pc >= 0x80125800 && v_pc <= 0x80125A64 { f_80125800(p); return; }
            if v_pc >= 0x80125A7C && v_pc <= 0x80125D6C { f_80125a7c(p); return; }
            if v_pc >= 0x80125D8C && v_pc <= 0x80125FBC { f_80125d8c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80124004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124004 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x8012400C => {
                cyc += 3;
                p.r[2] = 0x0000029D;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 670 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124214; return; }
                cur_pc = 0x80124018;
            }
            0x80124018 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 521 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80124038 } else { 0x80124020 };
            }
            0x80124020 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 519 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124028;
            }
            0x80124028 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80124234; return; }
                cur_pc = 0x80124030;
            }
            0x80124030 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124038 => {
                cyc += 3;
                p.r[2] = 0x000002AC;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x000002AE;
                if b_taken { p.cycles = cyc; p.pc = 0x8012419C; return; }
                cur_pc = 0x80124044;
            }
            0x80124044 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801241EC; return; }
                cur_pc = 0x8012404C;
            }
            0x8012404C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124054 => {
                cyc += 3;
                p.r[2] = 0x00000BBD;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 3006 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124324; return; }
                cur_pc = 0x80124060;
            }
            0x80124060 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000915;
                cur_pc = if b_taken { 0x801240AC } else { 0x80124068 };
            }
            0x80124068 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2326 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124114; return; }
                cur_pc = 0x80124070;
            }
            0x80124070 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002B3;
                cur_pc = if b_taken { 0x80124090 } else { 0x80124078 };
            }
            0x80124078 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000914;
                if b_taken { p.cycles = cyc; p.pc = 0x801241C4; return; }
                cur_pc = 0x80124080;
            }
            0x80124080 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801240F4; return; }
                cur_pc = 0x80124088;
            }
            0x80124088 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124090 => {
                cyc += 3;
                p.r[2] = 0x00000BBB;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000BBC;
                if b_taken { p.cycles = cyc; p.pc = 0x801242D0; return; }
                cur_pc = 0x8012409C;
            }
            0x8012409C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80124304; return; }
                cur_pc = 0x801240A4;
            }
            0x801240A4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x801240AC => {
                cyc += 3;
                p.r[2] = 0x00000C80;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 3201 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124364; return; }
                cur_pc = 0x801240B8;
            }
            0x801240B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C1D;
                if b_taken { p.cycles = cyc; p.pc = 0x801240D8; return; }
                cur_pc = 0x801240C0;
            }
            0x801240C0 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000C1F;
                if b_taken { p.cycles = cyc; p.pc = 0x80124344; return; }
                cur_pc = 0x801240C8;
            }
            0x801240C8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8012417C; return; }
                cur_pc = 0x801240D0;
            }
            0x801240D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801240d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801240D8 => {
                cyc += 3;
                p.r[2] = 0x00000FA0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000FA5;
                if b_taken { p.cycles = cyc; p.pc = 0x80124280; return; }
                cur_pc = 0x801240E4;
            }
            0x801240E4 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801242A8; return; }
                cur_pc = 0x801240EC;
            }
            0x801240EC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x801240F4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124108;
            }
            0x80124108 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000690), p.r[4]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124114 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124128;
            }
            0x80124128 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000694), p.r[4]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124134 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124148;
            }
            0x80124148 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F664;
                p.r[2] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x801242F4; return;
            }
            0x8012415C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124170;
            }
            0x80124170 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000698), p.r[4]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x8012417C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124190;
            }
            0x80124190 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000069C), p.r[4]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x8012419C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x801241B0;
            }
            0x801241B0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F680;
                p.r[2] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x801242F4; return;
            }
            0x801241C4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x801241D8;
            }
            0x801241D8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F694;
                p.r[2] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x801242F4; return;
            }
            0x801241EC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124200;
            }
            0x80124200 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F6A8;
                p.r[2] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x801242F4; return;
            }
            0x80124214 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124228;
            }
            0x80124228 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006A0), p.r[4]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            0x80124234 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80124248;
            }
            0x80124248 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006B4));
                                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x8012425C;
            }
            0x8012425C => {
                cyc += 9;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F784;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[4]);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[5] as u16);
                p.w32(p.r[28].wrapping_add(0x000006B4), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012437C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124280 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x80124294 };
            }
            0x80124294 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F914;
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x801242F4;
            }
            0x801242A8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x801242BC };
            }
            0x801242BC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F928;
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x801242F4;
            }
            0x801242D0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x801242E4 };
            }
            0x801242E4 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F93C;
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x801242F4;
            }
            0x801242F4 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x8012437C;
            }
            0x80124304 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x80124318 };
            }
            0x80124318 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006A4), p.r[4]);
                cur_pc = 0x8012437C;
            }
            0x80124324 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x80124338 };
            }
            0x80124338 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006A8), p.r[4]);
                cur_pc = 0x8012437C;
            }
            0x80124344 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x80124358 };
            }
            0x80124358 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006AC), p.r[4]);
                cur_pc = 0x8012437C;
            }
            0x80124364 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012437C } else { 0x80124378 };
            }
            0x80124378 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000006B0), p.r[4]);
                cur_pc = 0x8012437C;
            }
            0x8012437C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124384 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.r[2] = if (p.r[16] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = if b_taken { 0x801243F8 } else { 0x801243AC };
            }
            0x801243AC => {
                cyc += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFA);
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFF9);
                cur_pc = if b_taken { 0x801243CC } else { 0x801243BC };
            }
            0x801243BC => {
                cyc += 4;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F5E4;
                p.r[2] = ((p.r[16] as i32) >> 4) as u32;
                cur_pc = 0x801243E4;
            }
            0x801243CC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000002B1;
                cur_pc = if b_taken { 0x801243FC } else { 0x801243D8 };
            }
            0x801243D8 => {
                cyc += 3;
                p.r[2] = ((p.r[16] as i32) >> 4) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F624;
                cur_pc = 0x801243E4;
            }
            0x801243E4 => {
                cyc += 5;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x801243F8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151F14; return;
            }
            0x801243F8 => {
                cyc += 1;
                p.r[2] = 0x000002B1;
                cur_pc = 0x801243FC;
            }
            0x801243FC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 690 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x80124558 } else { 0x80124404 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124404(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124404 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 518 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80124484 } else { 0x8012440C };
            }
            0x8012440C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 516 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012443C } else { 0x80124414 };
            }
            0x80124414 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 500 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012453C; return; }
                cur_pc = 0x8012441C;
            }
            0x8012441C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 511 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124668; return; }
                cur_pc = 0x80124424;
            }
            0x80124424 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000202;
                if b_taken { p.cycles = cyc; p.pc = 0x801245CC; return; }
                cur_pc = 0x8012442C;
            }
            0x8012442C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8012453C; return; }
                cur_pc = 0x80124434;
            }
            0x80124434 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x8012443C => {
                cyc += 3;
                p.r[2] = 0x0000029D;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 670 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801245C0; return; }
                cur_pc = 0x80124448;
            }
            0x80124448 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 521 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80124468 } else { 0x80124450 };
            }
            0x80124450 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 519 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124668; return; }
                cur_pc = 0x80124458;
            }
            0x80124458 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801245CC; return; }
                cur_pc = 0x80124460;
            }
            0x80124460 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x80124468 => {
                cyc += 3;
                p.r[2] = 0x000002AC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000002AE;
                if b_taken { p.cycles = cyc; p.pc = 0x80124570; return; }
                cur_pc = 0x80124474;
            }
            0x80124474 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x801245A8; return; }
                cur_pc = 0x8012447C;
            }
            0x8012447C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x80124484 => {
                cyc += 3;
                p.r[2] = 0x00000BBD;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3006 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124644; return; }
                cur_pc = 0x80124490;
            }
            0x80124490 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000915;
                if b_taken { p.cycles = cyc; p.pc = 0x801244DC; return; }
                cur_pc = 0x80124498;
            }
            0x80124498 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2326 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124530; return; }
                cur_pc = 0x801244A0;
            }
            0x801244A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002B3;
                cur_pc = if b_taken { 0x801244C0 } else { 0x801244A8 };
            }
            0x801244A8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000914;
                if b_taken { p.cycles = cyc; p.pc = 0x8012458C; return; }
                cur_pc = 0x801244B0;
            }
            0x801244B0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80124524; return; }
                cur_pc = 0x801244B8;
            }
            0x801244B8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x801244C0 => {
                cyc += 3;
                p.r[2] = 0x00000BBB;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000BBC;
                if b_taken { p.cycles = cyc; p.pc = 0x8012461C; return; }
                cur_pc = 0x801244CC;
            }
            0x801244CC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x80124638 } else { 0x801244D4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801244d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801244D4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x801244DC => {
                cyc += 3;
                p.r[2] = 0x00000C80;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3201 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012465C; return; }
                cur_pc = 0x801244E8;
            }
            0x801244E8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C1D;
                cur_pc = if b_taken { 0x80124508 } else { 0x801244F0 };
            }
            0x801244F0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000C1F;
                if b_taken { p.cycles = cyc; p.pc = 0x80124650; return; }
                cur_pc = 0x801244F8;
            }
            0x801244F8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                cur_pc = if b_taken { 0x80124564 } else { 0x80124500 };
            }
            0x80124500 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x80124508 => {
                cyc += 3;
                p.r[2] = 0x00000FA0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000FA5;
                cur_pc = if b_taken { 0x801245E8 } else { 0x80124514 };
            }
            0x80124514 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18] << 2;
                cur_pc = if b_taken { 0x80124604 } else { 0x8012451C };
            }
            0x8012451C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80124668; return;
            }
            0x80124524 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000690));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124530 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000694));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x8012453C => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F664;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124558 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000698));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124564 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000069C));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124570 => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F680;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x8012458C => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F694;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x801245A8 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F6A8;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x801245C0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A0));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x801245CC => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F784;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x801245E8 => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F914;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124604 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F928;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x8012461C => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F93C;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124638 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A4));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            0x80124644 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006A8));
                p.cycles = cyc; p.pc = 0x80124660; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124650(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124650 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006AC));
                cur_pc = 0x80124660;
            }
            0x8012465C => {
                cyc += 1;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006B0));
                cur_pc = 0x80124660;
            }
            0x80124660 => {
                cyc += 2;
                p.r[31] = 0x80124668;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151F14; return;
            }
            0x80124668 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124684 => {
                cyc += 9;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F6A8;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801246A8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000011C));
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80124710 } else { 0x801246B8 };
            }
            0x801246B8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80124710 } else { 0x801246CC };
            }
            0x801246CC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000018));
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80124710 } else { 0x801246DC };
            }
            0x801246DC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = ((p.r[5] as i32) >> 4) as u32;
                cur_pc = if b_taken { 0x80124710 } else { 0x801246F0 };
            }
            0x801246F0 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80124710 } else { 0x801246FC };
            }
            0x801246FC => {
                cyc += 5;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F4E4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x80124710;
            }
            0x80124710 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124718 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80124728 } else { 0x80124724 };
            }
            0x80124724 => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x80124728;
            }
            0x80124728 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[3] = ((p.r[4] as i32) >> 4) as u32;
                cur_pc = if b_taken { 0x80124734 } else { 0x80124730 };
            }
            0x80124730 => {
                cyc += 1;
                p.r[5] = 0x00000002;
                cur_pc = 0x80124734;
            }
            0x80124734 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80124784 } else { 0x80124740 };
            }
            0x80124740 => {
                cyc += 7;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F4E4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80124784 } else { 0x8012475C };
            }
            0x8012475C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[5] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80124784 } else { 0x80124778 };
            }
            0x80124778 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[3]);
                                p.w8(p.r[2].wrapping_add(0x00000007), p.r[5] as u8);
                cur_pc = 0x80124784;
            }
            0x80124784 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012478C => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801247F8; return; }
                cur_pc = 0x80124794;
            }
            0x80124794 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x801247F8; return; }
                cur_pc = 0x801247A8;
            }
            0x801247A8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[5] = p.r[2] >> 4;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801247F8 } else { 0x801247C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801247c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801247C0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[6] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 1;
                cur_pc = if b_taken { 0x801247F8 } else { 0x801247D8 };
            }
            0x801247D8 => {
                cyc += 8;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F524;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x801247F8;
            }
            0x801247F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124800 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                cur_pc = if b_taken { 0x801248C0 } else { 0x8012480C };
            }
            0x8012480C => {
                cyc += 6;
                p.r[7] = 0x00000000;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F524;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80124824;
            }
            0x80124824 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[6]);
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x801248B0 } else { 0x80124834 };
            }
            0x80124834 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80124880 } else { 0x8012483C };
            }
            0x8012483C => {
                cyc += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801248B0 } else { 0x80124868 };
            }
            0x80124868 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                cur_pc = 0x801248B4;
            }
            0x80124880 => {
                cyc += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801248B0 } else { 0x801248AC };
            }
            0x801248AC => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x801248B0;
            }
            0x801248B0 => {
                cyc += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                cur_pc = 0x801248B4;
            }
            0x801248B4 => {
                cyc += 3;
                p.r[2] = if (p.r[7] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124824 } else { 0x801248C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801248C0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801248C8 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFE6F);
                p.r[5] = if p.r[5] < 0x0000001E { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x80124934 } else { 0x801248D8 };
            }
            0x801248D8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801248F8 } else { 0x801248EC };
            }
            0x801248EC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000016)) as u32;
                p.r[5] = p.r[2] & 0xFFFF;
                cur_pc = 0x80124918;
            }
            0x801248F8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80124934 } else { 0x8012490C };
            }
            0x8012490C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                cur_pc = 0x80124918;
            }
            0x80124918 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80124934 } else { 0x80124924 };
            }
            0x80124924 => {
                cyc += 4;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F6BC;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80124934;
            }
            0x80124934 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012493C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFE6F);
                p.r[4] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x801249C8; return; }
                cur_pc = 0x80124950;
            }
            0x80124950 => {
                cyc += 11;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F6BC;
                p.r[2] = p.r[5] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x80124998 } else { 0x8012497C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012497c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012497C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801249C8 } else { 0x80124984 };
            }
            0x80124984 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4]);
                p.r[31] = 0x80124990;
                p.r[5] = p.r[6];
                p.cycles = cyc; p.pc = 0x801249D8; return;
            }
            0x80124990 => {
                cyc += 2;
                cur_pc = 0x801249C8;
            }
            0x80124998 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                cur_pc = if b_taken { 0x801249C8 } else { 0x801249B4 };
            }
            0x801249B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801249C8 } else { 0x801249BC };
            }
            0x801249BC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4]);
                p.r[31] = 0x801249C8;
                p.r[5] = p.r[6];
                p.cycles = cyc; p.pc = 0x801249EC; return;
            }
            0x801249C8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801249D8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x801249E4 } else { 0x801249E0 };
            }
            0x801249E0 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000014), p.r[5] as u8);
                cur_pc = 0x801249E4;
            }
            0x801249E4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801249EC => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x801249F8 } else { 0x801249F4 };
            }
            0x801249F4 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000012), p.r[5] as u8);
                cur_pc = 0x801249F8;
            }
            0x801249F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124A00 => {
                cyc += 9;
                p.r[5] = 0x00000000;
                p.r[9] = 0x80190000;
                p.r[9] = 0x8018F524;
                p.r[8] = 0x80190000;
                p.r[8] = 0x8018F624;
                p.r[7] = 0x80190000;
                p.r[7] = 0x8018F5E4;
                p.r[6] = 0x80190000;
                p.r[6] = 0x8018F4E4;
                cur_pc = 0x80124A24;
            }
            0x80124A24 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[3] = p.r[9];
                p.w32(p.r[6], 0u32);
                p.w32(p.r[7], 0u32);
                p.w32(p.r[8], 0u32);
                cur_pc = 0x80124A38;
            }
            0x80124A38 => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124A38 } else { 0x80124A4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124A4C => {
                cyc += 7;
                p.r[9] = p.r[9].wrapping_add(0x0000000C);
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124A24 } else { 0x80124A68 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124A68 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000001D8), 0u32);
                p.r[5] = 0x00000000;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F6BC;
                cur_pc = 0x80124A78;
            }
            0x80124A78 => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124A78 } else { 0x80124A8C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124A8C => {
                cyc += 5;
                p.r[5] = 0x00000000;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018F84C;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F784;
                cur_pc = 0x80124AA0;
            }
            0x80124AA0 => {
                cyc += 7;
                p.w32(p.r[3], 0u32);
                p.w32(p.r[4], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124AA0 } else { 0x80124ABC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124ABC => {
                cyc += 13;
                p.r[5] = 0x00000000;
                p.r[9] = 0x80190000;
                p.r[9] = 0x8018F6A8;
                p.r[8] = 0x80190000;
                p.r[8] = 0x8018F694;
                p.r[7] = 0x80190000;
                p.r[7] = 0x8018F680;
                p.r[6] = 0x80190000;
                p.r[6] = 0x8018F93C;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018F928;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F914;
                cur_pc = 0x80124AF0;
            }
            0x80124AF0 => {
                cyc += 15;
                p.w32(p.r[3], 0u32);
                p.w32(p.r[4], 0u32);
                p.w32(p.r[6], 0u32);
                p.w32(p.r[7], 0u32);
                p.w32(p.r[8], 0u32);
                p.w32(p.r[9], 0u32);
                p.r[9] = p.r[9].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124AF0 } else { 0x80124B2C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124B2C => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x0000069C), 0u32);
                p.r[5] = 0x00000000;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F664;
                p.cycles = cyc; p.pc = 0x80124B3C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124b3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124B3C => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124B3C } else { 0x80124B50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124B50 => {
                cyc += 12;
                p.w32(p.r[28].wrapping_add(0x000006A4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006A8), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000698), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006AC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B0), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000790), 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6045A, 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000006B8), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124B80 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = 0x8018F5E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = 0x8018F950;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[4] = 0x8018F950;
                cur_pc = 0x80124BAC;
            }
            0x80124BAC => {
                cyc += 2;
                p.r[31] = 0x80124BB4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80151F14; return;
            }
            0x80124BB4 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = 0x00000000;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000108);
                p.r[31] = 0x80124BCC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80151F14; return;
            }
            0x80124BCC => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80124BAC } else { 0x80124BD8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124BD8 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124BF4 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000001D8), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124C00 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80124C30 } else { 0x80124C14 };
            }
            0x80124C14 => {
                cyc += 7;
                p.r[4] = p.r[3] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F950;
                p.r[31] = 0x80124C30;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80151F14; return;
            }
            0x80124C30 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124C40 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = ((p.r[4] as i32) >> 4) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                if b_taken { p.cycles = cyc; p.pc = 0x80124EB0; return; }
                cur_pc = 0x80124C70;
            }
            0x80124C70 => {
                cyc += 3;
                p.r[2] = if (p.r[19] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80124EB0; return; }
                cur_pc = 0x80124C7C;
            }
            0x80124C7C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000001D8));
                                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[19] << 5;
                if b_taken { p.cycles = cyc; p.pc = 0x80124EB0; return; }
                cur_pc = 0x80124C8C;
            }
            0x80124C8C => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[17] = p.r[2] << 3;
                p.r[22] = 0x80190000;
                p.r[22] = 0x8018F950;
                p.r[20] = p.r[17].wrapping_add(p.r[22]);
                p.r[4] = p.r[20];
                p.r[21] = p.r[5];
                p.r[31] = 0x80124CB0;
                p.r[6] = 0x00000005;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x80124CB0 => {
                cyc += 9;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000014));
                                p.r[2] = p.r8(p.r[3]) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80124DA4; return; }
                cur_pc = 0x80124CD4;
            }
            0x80124CD4 => {
                cyc += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[6] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[6];
                cur_pc = if b_taken { 0x80124CF4 } else { 0x80124CF0 };
            }
            0x80124CF0 => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80124CF4;
            }
            0x80124CF4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[5]) as u32;
                                let b_taken = p.r[2] != p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x80124DA4; return; }
                cur_pc = 0x80124D04;
            }
            0x80124D04 => {
                cyc += 6;
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[16] = p.r[22].wrapping_add(0x00000020);
                if b_taken { p.cycles = cyc; p.pc = 0x80124DA4; return; }
                cur_pc = 0x80124D1C;
            }
            0x80124D1C => {
                cyc += 5;
                p.r[16] = p.r[17].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[5] = p.r[18];
                p.r[31] = 0x80124D30;
                p.r[6] = 0x00000009;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x80124D30 => {
                cyc += 12;
                p.r[17] = p.r[16];
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[20]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80124D8C; return; }
                cur_pc = 0x80124D60;
            }
            0x80124D60 => {
                cyc += 2;
                p.r[5] = p.r[18];
                p.r[4] = p.r[17];
                cur_pc = 0x80124D68;
            }
            0x80124D68 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x80124D8C; return; }
                cur_pc = 0x80124D68;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124d8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124D8C => {
                cyc += 6;
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFF964), p.r[17]);
                cur_pc = 0x80124DA4;
            }
            0x80124DA4 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000018));
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[20] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w32(p.r[1].wrapping_add(0xFFFFF968), p.r[3]);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x0000001C));
                                p.r[2] = p.r8(p.r[3]) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x80124EB0 } else { 0x80124DE0 };
            }
            0x80124DE0 => {
                cyc += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[6] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[6];
                cur_pc = if b_taken { 0x80124E00 } else { 0x80124DFC };
            }
            0x80124DFC => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80124E00;
            }
            0x80124E00 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[5]) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80124EB0 } else { 0x80124E10 };
            }
            0x80124E10 => {
                cyc += 6;
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[5] = p.r[18];
                cur_pc = if b_taken { 0x80124EB0 } else { 0x80124E28 };
            }
            0x80124E28 => {
                cyc += 6;
                p.r[16] = 0x80190000;
                p.r[16] = 0x8018F9E4;
                p.r[17] = p.r[20].wrapping_add(p.r[16]);
                p.r[4] = p.r[17];
                p.r[31] = 0x80124E40;
                p.r[6] = 0x00000009;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x80124E40 => {
                cyc += 11;
                p.w8(p.r[17].wrapping_add(0x00000013), 0u32 as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFF6C);
                p.r[16] = p.r[20].wrapping_add(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[16]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80124E98 } else { 0x80124E6C };
            }
            0x80124E6C => {
                cyc += 2;
                p.r[5] = p.r[18];
                p.r[4] = p.r[17];
                cur_pc = 0x80124E74;
            }
            0x80124E74 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80124E74 } else { 0x80124E98 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124E98 => {
                cyc += 6;
                p.r[2] = p.r[19] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFF96C), p.r[17]);
                cur_pc = 0x80124EB0;
            }
            0x80124EB0 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124EDC => {
                cyc += 7;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018F784;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124EF8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = 0x000003D4;
                cur_pc = 0x80124F08;
            }
            0x80124F08 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000009D4), p.r[3] as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFEC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80124F08 } else { 0x80124F20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80124F20 => {
                cyc += 2;
                p.r[31] = 0x80124F28;
                p.cycles = cyc; p.pc = 0x80125844; return;
            }
            0x80124F28 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124F38 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80124F5C;
                p.r[16] = p.r[6];
                p.cycles = cyc; p.pc = 0x801250DC; return;
            }
            0x80124F5C => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80124F84 } else { 0x80124F68 };
            }
            0x80124F68 => {
                cyc += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CF4E8;
                p.r[5] = p.r[17];
                p.r[31] = 0x80124F7C;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80124F7C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801250B0; return;
            }
            0x80124F84 => {
                cyc += 22;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x801909D0;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[3], p.r[17] as u16);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[18] as u16);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[17].wrapping_add(0xFFFFFE0C);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000006), 0u32 as u8);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = if p.r[4] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x801250B0; return; }
                cur_pc = 0x80124FDC;
            }
            0x80124FDC => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF518));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80124FF4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012506C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124ffc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80124FFC => {
                cyc += 2;
                p.r[2] = 0x00000002;
                cur_pc = 0x8012506C;
            }
            0x80125004 => {
                cyc += 2;
                p.r[2] = 0x00000004;
                cur_pc = 0x8012506C;
            }
            0x8012500C => {
                cyc += 2;
                p.r[2] = 0x00000008;
                cur_pc = 0x8012506C;
            }
            0x80125014 => {
                cyc += 7;
                p.r[2] = 0x0000000C;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0x000001FC;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0x00000207;
                cur_pc = if b_taken { 0x80125038 } else { 0x80125030 };
            }
            0x80125030 => {
                cyc += 2;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436E, 16, p.r[18] as u16);
                cur_pc = 0x80125038;
            }
            0x80125038 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0x000001FD;
                cur_pc = if b_taken { 0x80125048 } else { 0x80125040 };
            }
            0x80125040 => {
                cyc += 2;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64379, 16, p.r[18] as u16);
                cur_pc = 0x80125048;
            }
            0x80125048 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                cur_pc = if b_taken { 0x801250B0 } else { 0x80125050 };
            }
            0x80125050 => {
                cyc += 4;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6437A, 0, p.r[18] as u16);
                cur_pc = 0x801250B0;
            }
            0x80125060 => {
                cyc += 2;
                p.r[2] = 0x0000000F;
                cur_pc = 0x8012506C;
            }
            0x80125068 => {
                cyc += 1;
                p.r[2] = 0x00000012;
                cur_pc = 0x8012506C;
            }
            0x8012506C => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                cur_pc = 0x801250B0;
            }
            0x80125080 => {
                cyc += 7;
                p.r[2] = 0x00000019;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.w32(p.r[28].wrapping_add(0x000001DC), p.r[5]);
                cur_pc = 0x801250B0;
            }
            0x8012509C => {
                cyc += 5;
                p.r[2] = 0x00000019;
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.w32(p.r[28].wrapping_add(0x000001E0), p.r[5]);
                cur_pc = 0x801250B0;
            }
            0x801250B0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801250CC => {
                cyc += 4;
                p.r[2] = 0x80190000;
                p.r[2] = 0x801909D0;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801250DC => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = 0x00000000;
                cur_pc = 0x801250E4;
            }
            0x801250E4 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000009D4)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80125110 } else { 0x801250FC };
            }
            0x801250FC => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x801250E4 } else { 0x8012510C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012510C => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80125110;
            }
            0x80125110 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80125118 => {
                cyc += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[7] = p.r[4];
                p.r[8] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180BC0;
                p.r[2] = p.op_lwl(0x80180BC3, p.r[2]);
                p.r[2] = p.op_lwr(0x80180BC0, p.r[2]);
                p.r[3] = p.op_lwl(0x80180BC7, p.r[3]);
                p.r[3] = p.op_lwr(0x80180BC4, p.r[3]);
                p.op_swl(p.r[29].wrapping_add(0x0000002B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.op_swl(p.r[29].wrapping_add(0x0000002F), p.r[3]);
                p.op_swr(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.r[5] = 0xFFFFFFFF;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80190000;
                p.r[3] = 0x801909D0;
                cur_pc = 0x80125170;
            }
            0x80125170 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x801251B8; return; }
                cur_pc = 0x80125188;
            }
            0x80125188 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                p.cycles = cyc; p.pc = if b_taken { 0x801251B8 } else { 0x801251A0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801251a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801251A0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801251B8 } else { 0x801251B4 };
            }
            0x801251B4 => {
                cyc += 1;
                p.r[5] = p.r[4];
                cur_pc = 0x801251B8;
            }
            0x801251B8 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                if b_taken { p.cycles = cyc; p.pc = 0x80125170; return; }
                cur_pc = 0x801251C8;
            }
            0x801251C8 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80125208 } else { 0x801251D0 };
            }
            0x801251D0 => {
                cyc += 14;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x801909D0;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80125210 } else { 0x80125208 };
            }
            0x80125208 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x80125210 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80125248 } else { 0x80125220 };
            }
            0x80125220 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125240;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125240 => {
                cyc += 2;
                cur_pc = 0x80125268;
            }
            0x80125248 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125268;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8012493C; return;
            }
            0x80125268 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE0C);
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[3] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80125820; return; }
                cur_pc = 0x80125288;
            }
            0x80125288 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF570));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801252A0 => {
                cyc += 2;
                p.r[31] = 0x801252A8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801252A8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801252C0 } else { 0x801252B0 };
            }
            0x801252B0 => {
                cyc += 2;
                p.r[31] = 0x801252B8;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801252B8 => {
                cyc += 2;
                cur_pc = 0x801252CC;
            }
            0x801252C0 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[31] = 0x801252CC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801252CC => {
                cyc += 2;
                p.r[31] = 0x801252D4;
                p.r[18] = p.r[17].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801252D4 => {
                cyc += 2;
                p.r[31] = 0x801252DC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801252DC => {
                cyc += 5;
                p.r[4] = 0x0000001E;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801252F0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801252F0 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801252FC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801123E4; return;
            }
            0x801252FC => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80125310;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124EDC; return;
            }
            0x80125310 => {
                cyc += 6;
                p.r[16] = p.r[2];
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80125364; return; }
                cur_pc = 0x80125328;
            }
            0x80125328 => {
                cyc += 14;
                p.r[4] = p.r[16];
                p.r[5] = p.r[18];
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000002;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x0000003C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80125360;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125360(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80125360 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x80125364;
            }
            0x80125364 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x80125370 => {
                cyc += 4;
                p.r[16] = p.r[17].wrapping_add(0x00000008);
                p.r[4] = p.r[16];
                p.r[31] = 0x80125380;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111538; return;
            }
            0x80125380 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012538C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x8012538C => {
                cyc += 3;
                p.r[4] = 0x00000002;
                p.r[31] = 0x80125398;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x80125398 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x801253A0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = 0x801253B4;
            }
            0x801253B4 => {
                cyc += 4;
                p.r[5] = 0x00000332;
                p.r[6] = 0x00000332;
                p.r[31] = 0x801253C4;
                p.r[7] = 0x00000332;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x801253C4 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x801253D4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111538; return;
            }
            0x801253D4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801253E0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x801253E0 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x801253F0;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x801253F0 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x801253B4 } else { 0x801253FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801253FC => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x80125404 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = 0x80125418;
            }
            0x80125418 => {
                cyc += 4;
                p.r[5] = 0x00000332;
                p.r[6] = 0x00000332;
                p.r[31] = 0x80125428;
                p.r[7] = 0x00000332;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x80125428 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x80125438;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111538; return;
            }
            0x80125438 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x80125444;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x80125444 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x80125454;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x80125454 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80125418 } else { 0x80125460 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80125460 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x80125468 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x80125478;
            }
            0x80125478 => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[5] = 0x00000199;
                p.r[6] = 0x00000199;
                p.r[31] = 0x8012548C;
                p.r[7] = 0x00000199;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8012548C => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[4]);
                p.r[31] = 0x8012549C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8012549C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801254A8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801254a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801254A8 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x801254B8;
                p.r[4] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x801254B8 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80125478; return; }
                cur_pc = 0x801254C4;
            }
            0x801254C4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x000001FC;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80125520 } else { 0x801254DC };
            }
            0x801254DC => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80190DB8;
                p.r[2] = p.ram[0x6436E] & 0xFFFF;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80125520 } else { 0x801254F4 };
            }
            0x801254F4 => {
                cyc += 11;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6436F, 0, 0u32 as u16);
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125520;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125520 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x00000207;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80125574 } else { 0x80125538 };
            }
            0x80125538 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80190DE4;
                p.r[2] = p.ram[0x64379] & 0xFFFF;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80125574 } else { 0x80125550 };
            }
            0x80125550 => {
                cyc += 9;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125574;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125574 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x000001FD;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000100;
                cur_pc = if b_taken { 0x801255C8 } else { 0x8012558C };
            }
            0x8012558C => {
                cyc += 6;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80190DE4;
                p.r[3] = p.ram[0x64379] & 0xFFFF;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801255C8 } else { 0x801255A4 };
            }
            0x801255A4 => {
                cyc += 9;
                p.w8(p.r[4], p.r[2] as u8);
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801255C8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801255C8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x000001FE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80125824; return; }
                cur_pc = 0x801255E0;
            }
            0x801255E0 => {
                cyc += 4;
                p.r[16] = 0x00000000;
                p.r[19] = 0x80190000;
                p.r[19] = 0x80190DFC;
                p.r[18] = 0x00000000;
                cur_pc = 0x801255F0;
            }
            0x801255F0 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80125688 } else { 0x80125610 };
            }
            0x80125610 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[19]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80125688 } else { 0x80125620 };
            }
            0x80125620 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00000DFD)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80125688 } else { 0x80125638 };
            }
            0x80125638 => {
                cyc += 9;
                p.w8(p.r[19], p.r[2] as u8);
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012565C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8012565C => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80125674 } else { 0x80125664 };
            }
            0x80125664 => {
                cyc += 2;
                p.r[31] = 0x8012566C;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x8012566C => {
                cyc += 2;
                p.r[4] = 0x00000004;
                cur_pc = 0x80125680;
            }
            0x80125674 => {
                cyc += 2;
                p.r[31] = 0x8012567C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x8012567C => {
                cyc += 1;
                p.r[4] = 0x00000005;
                cur_pc = 0x80125680;
            }
            0x80125680 => {
                cyc += 2;
                p.r[31] = 0x80125688;
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x80125688 => {
                cyc += 5;
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                if !b_taken { p.cycles = cyc; p.pc = 0x8012569C; return; }
                cur_pc = 0x801255F0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012569c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012569C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x801256A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[16] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x00000110);
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                cur_pc = 0x801256B4;
            }
            0x801256B4 => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.r[5] = 0x000000CC;
                p.r[6] = 0x000000CC;
                p.r[31] = 0x801256C8;
                p.r[7] = 0x000000CC;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x801256C8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[31] = 0x801256D4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801256D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801256F4 } else { 0x801256E0 };
            }
            0x801256E0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801256EC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x801256EC => {
                cyc += 2;
                cur_pc = 0x80125700;
            }
            0x801256F4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x80125700;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x80125700 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x8012570C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x8012570C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x8012571C;
                p.r[4] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x8012571C => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801256B4 } else { 0x80125728 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80125728 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x000001FA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801257A8 } else { 0x80125740 };
            }
            0x80125740 => {
                cyc += 2;
                p.r[31] = 0x80125748;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80118F38; return;
            }
            0x80125748 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = 0x00000004;
                p.r[6] = 0x00000000;
                p.r[16] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80125764;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125764 => {
                cyc += 3;
                p.r[2] = 0x00000019;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = 0x80125770;
            }
            0x80125770 => {
                cyc += 4;
                p.r[5] = 0x00000199;
                p.r[6] = 0x00000199;
                p.r[31] = 0x80125780;
                p.r[7] = 0x00000199;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x80125780 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[4] = 0x00000004;
                p.r[31] = 0x80125790;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x80125790 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80125770 } else { 0x801257A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801257A0 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80125824; return;
            }
            0x801257A8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x000001FB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80125824; return; }
                cur_pc = 0x801257C0;
            }
            0x801257C0 => {
                cyc += 2;
                p.r[31] = 0x801257C8;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80118F38; return;
            }
            0x801257C8 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000000;
                p.r[16] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801257E4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801257E4 => {
                cyc += 3;
                p.r[2] = 0x00000019;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                cur_pc = 0x801257F0;
            }
            0x801257F0 => {
                cyc += 4;
                p.r[5] = 0x00000199;
                p.r[6] = 0x00000199;
                p.r[31] = 0x80125800;
                p.r[7] = 0x00000199;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125800(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80125800 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[4] = 0x00000004;
                p.r[31] = 0x80125810;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80112C90; return;
            }
            0x80125810 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                if b_taken { p.cycles = cyc; p.pc = 0x801257F0; return; }
                cur_pc = 0x80125820;
            }
            0x80125820 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x80125824;
            }
            0x80125824 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80125844 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                p.r[3] = 0x00000000;
                cur_pc = 0x80125850;
            }
            0x80125850 => {
                cyc += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E58), p.r[5] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E8C), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000003C);
                cur_pc = if b_taken { 0x80125850 } else { 0x80125878 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80125878 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x000001E4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000001E8), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80125888 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = if (p.r[4] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80125980 } else { 0x801258C0 };
            }
            0x801258C0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[4] << 4;
                cur_pc = if b_taken { 0x80125980 } else { 0x801258D4 };
            }
            0x801258D4 => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80190E54;
                p.r[31] = 0x801258EC;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801258EC => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80125980 } else { 0x80125900 };
            }
            0x80125900 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[18] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[31] = 0x80125918;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x80125918 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[31] = 0x80125924;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x80125924 => {
                cyc += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(0x00001770);
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x8012595C;
                p.cycles = cyc; p.pc = 0x80125A18; return;
            }
            0x8012595C => {
                cyc += 5;
                p.r[4] = p.r[19];
                p.r[5] = p.r[20] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80125970;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125970 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001E4), p.r[2]);
                cur_pc = 0x80125980;
            }
            0x80125980 => {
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
            0x801259A4 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[4]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80190E54;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r[16];
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x801259E4;
                p.cycles = cyc; p.pc = 0x80125A18; return;
            }
            0x801259E4 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125A04;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80125A04 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80125A18 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80125A3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80125A3C => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80126434; return; }
                cur_pc = 0x80125A4C;
            }
            0x80125A4C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF5C8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80125A64 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.cycles = cyc; p.pc = if b_taken { 0x80125A94 } else { 0x80125A7C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125a7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80125A7C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80125BB8 } else { 0x80125A94 };
            }
            0x80125A94 => {
                cyc += 2;
                p.r[31] = 0x80125A9C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125A9C => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80125AAC } else { 0x80125AA8 };
            }
            0x80125AA8 => {
                cyc += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                cur_pc = 0x80125AAC;
            }
            0x80125AAC => {
                cyc += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125ABC;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125ABC => {
                cyc += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = 0xA03C1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003DB8));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125B08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125B08 => {
                cyc += 44;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003DBC));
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
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC0));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC4));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC8));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DCC));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80126424; return;
            }
            0x80125BB8 => {
                cyc += 2;
                p.r[31] = 0x80125BC0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125BC0 => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80125BD0 } else { 0x80125BCC };
            }
            0x80125BCC => {
                cyc += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                cur_pc = 0x80125BD0;
            }
            0x80125BD0 => {
                cyc += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125BE0;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125BE0 => {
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
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E18));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125C2C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125C2C => {
                cyc += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E1C));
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
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E20));
                p.cycles = cyc; p.pc = 0x801263F4; return;
            }
            0x80125C74 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80125CA4 } else { 0x80125C8C };
            }
            0x80125C8C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80125D8C; return; }
                cur_pc = 0x80125CA4;
            }
            0x80125CA4 => {
                cyc += 2;
                p.r[31] = 0x80125CAC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125CAC => {
                cyc += 48;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[6] = p.hi;
                p.r[19] = p.r[6].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E48));
                                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E4C));
                                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E50));
                                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E54));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E58));
                                cur_pc = 0x80125D6C;
            }
            0x80125D6C => {
                cyc += 8;
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E5C));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80126424; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125d8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80125D8C => {
                cyc += 2;
                p.r[31] = 0x80125D94;
                p.r[17] = 0xA03C0000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125D94 => {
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
                p.r[31] = 0x80125DC4;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125DC4 => {
                cyc += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E90));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125E08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125E08 => {
                cyc += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E94));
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
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E98));
                p.cycles = cyc; p.pc = 0x801263F4; return;
            }
            0x80125E50 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80125E80 } else { 0x80125E68 };
            }
            0x80125E68 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80125F48 } else { 0x80125E80 };
            }
            0x80125E80 => {
                cyc += 2;
                p.r[31] = 0x80125E88;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125E88 => {
                cyc += 48;
                p.r[19] = p.r[2] & 0x1;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ECC));
                                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED0));
                                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED4));
                                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED8));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003EDC));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003EE0));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80126424; return;
            }
            0x80125F48 => {
                cyc += 2;
                p.r[31] = 0x80125F50;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125F50 => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80125F60 } else { 0x80125F5C };
            }
            0x80125F5C => {
                cyc += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                cur_pc = 0x80125F60;
            }
            0x80125F60 => {
                cyc += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125F70;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125F70 => {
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
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003EFC));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125FBC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80125FBC => {
                cyc += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F00));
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
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F04));
                p.cycles = cyc; p.pc = 0x801263F4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

