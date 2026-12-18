// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80123108 {
        if v_pc < 0x801227FC {
            if v_pc >= 0x80122000 && v_pc <= 0x8012219C { f_80122000(p); return; }
            if v_pc >= 0x80122210 && v_pc <= 0x80122394 { f_80122210(p); return; }
            if v_pc >= 0x8012239C && v_pc <= 0x80122628 { f_8012239c(p); return; }
            if v_pc >= 0x80122630 && v_pc <= 0x801227E8 { f_80122630(p); return; }
        } else {
            if v_pc >= 0x801227FC && v_pc <= 0x801229D8 { f_801227fc(p); return; }
            if v_pc >= 0x801229EC && v_pc <= 0x80122B78 { f_801229ec(p); return; }
            if v_pc >= 0x80122B80 && v_pc <= 0x80122CE8 { f_80122b80(p); return; }
            if v_pc >= 0x80122D0C && v_pc <= 0x80122EE4 { f_80122d0c(p); return; }
            if v_pc >= 0x80122EF8 && v_pc <= 0x801230FC { f_80122ef8(p); return; }
        }
    } else {
        if v_pc < 0x80123730 {
            if v_pc >= 0x80123108 && v_pc <= 0x80123234 { f_80123108(p); return; }
            if v_pc >= 0x80123240 && v_pc <= 0x80123410 { f_80123240(p); return; }
            if v_pc >= 0x8012341C && v_pc <= 0x801235A0 { f_8012341c(p); return; }
            if v_pc >= 0x801235B4 && v_pc <= 0x8012371C { f_801235b4(p); return; }
        } else {
            if v_pc >= 0x80123730 && v_pc <= 0x80123940 { f_80123730(p); return; }
            if v_pc >= 0x8012394C && v_pc <= 0x80123C58 { f_8012394c(p); return; }
            if v_pc >= 0x80123C6C && v_pc <= 0x80123DB0 { f_80123c6c(p); return; }
            if v_pc >= 0x80123DDC && v_pc <= 0x80123FBC { f_80123ddc(p); return; }
            if v_pc >= 0x80123FC8 && v_pc <= 0x80123FFC { f_80123fc8(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80122000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122000 => {
                cyc += 7;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x0000002C), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012201C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000002C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                cur_pc = if b_taken { 0x80122060 } else { 0x80122040 };
            }
            0x80122040 => {
                cyc += 2;
                p.r[31] = 0x80122048;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x80122048 => {
                cyc += 6;
                p.r[2] = p.r[17] ^ p.r[2];
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[6] = 0x00000000;
                p.r[31] = 0x80122060;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x80122060 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122078 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801220A8 } else { 0x80122088 };
            }
            0x80122088 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801220A8 } else { 0x8012209C };
            }
            0x8012209C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w8(p.r[2].wrapping_add(0x00000007), p.r[5] as u8);
                cur_pc = 0x801220A8;
            }
            0x801220A8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801220B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801220E8 } else { 0x801220C0 };
            }
            0x801220C0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801220EC } else { 0x801220D4 };
            }
            0x801220D4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                cur_pc = 0x801220EC;
            }
            0x801220E8 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801220EC;
            }
            0x801220EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801220F4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012211C } else { 0x80122110 };
            }
            0x80122110 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                cur_pc = 0x8012211C;
            }
            0x8012211C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122124 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x801222D8; return; }
                cur_pc = 0x80122148;
            }
            0x80122148 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801222D8; return; }
                cur_pc = 0x80122158;
            }
            0x80122158 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012219C } else { 0x80122168 };
            }
            0x80122168 => {
                cyc += 2;
                p.r[31] = 0x80122170;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80122170 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80122180;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x80122180 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8012219C;
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x8012219C => {
                cyc += 29;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80122210;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122210(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122210 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122230 } else { 0x80122220 };
            }
            0x80122220 => {
                cyc += 2;
                p.r[31] = 0x80122228;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x80122228 => {
                cyc += 2;
                cur_pc = 0x801222CC;
            }
            0x80122230 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012225C } else { 0x80122248 };
            }
            0x80122248 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x8012225C;
            }
            0x8012225C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801222B4 } else { 0x8012226C };
            }
            0x8012226C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80122278;
                p.cycles = cyc; p.pc = 0x80138858; return;
            }
            0x80122278 => {
                cyc += 4;
                p.r[5] = 0x00000008;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012228C } else { 0x80122288 };
            }
            0x80122288 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80122288); return;
            }
            0x8012228C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801222A4 } else { 0x80122298 };
            }
            0x80122298 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x801222A4 } else { 0x801222A0 };
            }
            0x801222A0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801222A0); return;
            }
            0x801222A4 => {
                cyc += 4;
                p.r[5] = p.lo;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                cur_pc = 0x801222C4;
            }
            0x801222B4 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[5] = p.r[5] << 3;
                cur_pc = 0x801222C4;
            }
            0x801222C4 => {
                cyc += 2;
                p.r[31] = 0x801222CC;
                p.cycles = cyc; p.pc = 0x801566F8; return;
            }
            0x801222CC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x801222D8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151378; return;
            }
            0x801222D8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801222F0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80122324;
                p.r[20] = p.r[7];
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x80122324 => {
                cyc += 6;
                p.w32(p.r[17], p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = 0x8012233C;
                p.cycles = cyc; p.pc = 0x800D1B74; return;
            }
            0x8012233C => {
                cyc += 13;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000018), 0u32);
                p.w16(p.r[17].wrapping_add(0x0000001C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000020), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000024), p.r[16]);
                p.r[31] = 0x80122370;
                p.cycles = cyc; p.pc = 0x8015580C; return;
            }
            0x80122370 => {
                cyc += 2;
                p.r[31] = 0x80122378;
                p.cycles = cyc; p.pc = 0x801495C0; return;
            }
            0x80122378 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122394 } else { 0x80122388 };
            }
            0x80122388 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = 0x00000007;
                p.cycles = cyc; p.pc = 0x8012239C; return;
            }
            0x80122394 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012239C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012239c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012239C => {
                cyc += 2;
                p.r[31] = 0x801223A4;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155888; return;
            }
            0x801223A4 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000FF;
                p.r[7] = 0x000000FF;
                p.r[16] = 0x000000FF;
                p.r[31] = 0x801223C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x801223C0 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x000000FF;
                p.r[7] = 0x000000FF;
                p.r[31] = 0x801223D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x801223D8 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x000000FF;
                p.r[7] = 0x000000FF;
                p.r[31] = 0x801223F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x801223F0 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80122404;
                p.r[7] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80122404 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x80122418;
                p.r[7] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80122418 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x8012242C;
                p.r[7] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x8012242C => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000020;
                p.r[6] = 0x00000020;
                p.r[31] = 0x80122440;
                p.r[7] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80122440 => {
                cyc += 29;
                p.r[2] = 0x00000001;
                p.w32(p.r[17].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000060), 0u32);
                p.w32(p.r[17].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000128), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000092C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000958), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D68), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x0000003C;
                p.w32(p.r[17].wrapping_add(0x00000D5C), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000D60), p.r[19]);
                p.w32(p.r[17].wrapping_add(0x00000D64), p.r[20]);
                p.w32(p.r[17].wrapping_add(0x00000D74), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D78), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D6C), p.r[2]);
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
            0x801224B4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801224EC } else { 0x801224C8 };
            }
            0x801224C8 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000040), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[3]);
                cur_pc = 0x801224EC;
            }
            0x801224EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801224F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8012252C } else { 0x80122508 };
            }
            0x80122508 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000064), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[3]);
                cur_pc = 0x8012252C;
            }
            0x8012252C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122534 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < 32 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8012256C } else { 0x80122548 };
            }
            0x80122548 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x000000A8), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[3]);
                cur_pc = 0x8012256C;
            }
            0x8012256C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122574 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801225E8 } else { 0x80122588 };
            }
            0x80122588 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000012C), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000130), p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000134), p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000138), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000128), p.r[3]);
                cur_pc = 0x801225E8;
            }
            0x801225E8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801225F0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80122628 } else { 0x80122604 };
            }
            0x80122604 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000930), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x0000092C), p.r[3]);
                cur_pc = 0x80122628;
            }
            0x80122628 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122630(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122630 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122644;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801226B4; return;
            }
            0x80122644 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801226A0 } else { 0x80122654 };
            }
            0x80122654 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[4] = p.r[3];
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8012268C } else { 0x80122668 };
            }
            0x80122668 => {
                cyc += 1;
                p.r[3] = p.r[2].wrapping_add(p.r[16]);
                cur_pc = 0x8012266C;
            }
            0x8012266C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000934));
                                p.w32(p.r[3].wrapping_add(0x00000930), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8012266C } else { 0x8012268C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012268C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[2] = 0x00000001;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000092C), p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000092C));
                cur_pc = 0x801226A0;
            }
            0x801226A0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801226B4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x801226EC } else { 0x801226C4 };
            }
            0x801226C4 => {
                cyc += 1;
                p.r[6] = p.r[4];
                cur_pc = 0x801226C8;
            }
            0x801226C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000930));
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x801226F0 } else { 0x801226D8 };
            }
            0x801226D8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801226C8 } else { 0x801226EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801226EC => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801226F0;
            }
            0x801226F0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801226FC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80122748 } else { 0x80122710 };
            }
            0x80122710 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000095C), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000960), p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000958), p.r[3]);
                cur_pc = 0x80122748;
            }
            0x80122748 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122750 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122768;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80122768 => {
                cyc += 2;
                p.r[31] = 0x80122770;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80122770 => {
                cyc += 2;
                p.r[31] = 0x80122778;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80129010; return;
            }
            0x80122778 => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122790 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000092C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801227FC; return; }
                cur_pc = 0x801227B8;
            }
            0x801227B8 => {
                cyc += 1;
                p.r[16] = p.r[18];
                cur_pc = 0x801227BC;
            }
            0x801227BC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000930));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000930));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801227E8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801227E8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000092C));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x801227FC; return; }
                cur_pc = 0x801227BC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801227fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801227FC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122818 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000958));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x80122958 } else { 0x8012284C };
            }
            0x8012284C => {
                cyc += 1;
                p.r[21] = p.r[17];
                cur_pc = 0x80122850;
            }
            0x80122850 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000128));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0x00000000;
                cur_pc = if b_taken { 0x80122944 } else { 0x80122860 };
            }
            0x80122860 => {
                cyc += 2;
                p.r[19] = p.r[21];
                p.r[16] = p.r[17];
                cur_pc = 0x80122868;
            }
            0x80122868 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000095C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000012C));
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80122930 } else { 0x8012287C };
            }
            0x8012287C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000960));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000130));
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801228A0 } else { 0x80122890 };
            }
            0x80122890 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000130));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80122930 } else { 0x801228A0 };
            }
            0x801228A0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000134));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x801228F0 } else { 0x801228B0 };
            }
            0x801228B0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801228C8 } else { 0x801228B8 };
            }
            0x801228B8 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801228DC } else { 0x801228C0 };
            }
            0x801228C0 => {
                cyc += 2;
                cur_pc = 0x80122930;
            }
            0x801228C8 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80122904 } else { 0x801228D4 };
            }
            0x801228D4 => {
                cyc += 2;
                cur_pc = 0x80122930;
            }
            0x801228DC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[31] = 0x801228E8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801225F0; return;
            }
            0x801228E8 => {
                cyc += 2;
                cur_pc = 0x80122930;
            }
            0x801228F0 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[31] = 0x801228FC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x801228FC => {
                cyc += 2;
                cur_pc = 0x80122930;
            }
            0x80122904 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000138));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122930;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122930 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000128));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80122868 } else { 0x80122944 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80122944 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000958));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80122850 } else { 0x80122958 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80122958 => {
                cyc += 11;
                p.w32(p.r[17].wrapping_add(0x00000958), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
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
            0x80122984 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[19] = p.r[5];
                p.w8(p.r[19].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[19]);
                p.r[31] = 0x801229D8;
                p.r[5] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x801229D8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x801229EC;
                p.r[5] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801229ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801229EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000060));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x80122A44 } else { 0x801229FC };
            }
            0x801229FC => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x80122A00;
            }
            0x80122A00 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000064));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = p.r[19];
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000064));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122A30;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122A30 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000060));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80122A00 } else { 0x80122A44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80122A44 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x80122A9C } else { 0x80122A54 };
            }
            0x80122A54 => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x80122A58;
            }
            0x80122A58 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = p.r[19];
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122A88;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122A88 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80122A58 } else { 0x80122A9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80122A9C => {
                cyc += 2;
                p.r[31] = 0x80122AA4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80122AA4 => {
                cyc += 2;
                p.r[31] = 0x80122AAC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80122AAC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000D68));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122ADC } else { 0x80122ABC };
            }
            0x80122ABC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000000C));
                p.r[31] = 0x80122AC8;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x80122AC8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x80122ADC;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x80122ADC => {
                cyc += 2;
                p.r[31] = 0x80122AE4;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x80122AE4 => {
                cyc += 2;
                p.r[31] = 0x80122AEC;
                p.r[4] = p.r[19].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x80122AEC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122B08 } else { 0x80122AFC };
            }
            0x80122AFC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[31] = 0x80122B08;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x8012201C; return;
            }
            0x80122B08 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[19]);
                p.r[31] = 0x80122B14;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x80122B14 => {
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
            0x80122B34 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80122B54;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.cycles = cyc; p.pc = 0x80156528; return;
            }
            0x80122B54 => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0x0000001C);
                p.r[31] = 0x80122B60;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801564D8; return;
            }
            0x80122B60 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[31] = 0x80122B70;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x80122B70 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80122C4C; return;
            }
            0x80122B78 => {
                cyc += 2;
                p.r[31] = 0x80122B80;
                p.cycles = cyc; p.pc = 0x80152194; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122b80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122B80 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80122B9C } else { 0x80122B98 };
            }
            0x80122B98 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                cur_pc = 0x80122B9C;
            }
            0x80122B9C => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80122BBC } else { 0x80122BB8 };
            }
            0x80122BB8 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                cur_pc = 0x80122BBC;
            }
            0x80122BBC => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.r[31] = 0x80122BCC;
                p.cycles = cyc; p.pc = 0x80122790; return;
            }
            0x80122BCC => {
                cyc += 2;
                p.r[31] = 0x80122BD4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122818; return;
            }
            0x80122BD4 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x80122BE0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122984; return;
            }
            0x80122BE0 => {
                cyc += 2;
                p.r[31] = 0x80122BE8;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80122BE8 => {
                cyc += 2;
                p.r[31] = 0x80122BF0;
                p.r[4] = p.r[2].wrapping_sub(p.r[17]);
                p.cycles = cyc; p.pc = 0x801553C8; return;
            }
            0x80122BF0 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[3] = if (p.r[3] as i32) < 60 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x80122C44 } else { 0x80122C04 };
            }
            0x80122C04 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122C44 } else { 0x80122C18 };
            }
            0x80122C18 => {
                cyc += 2;
                p.r[31] = 0x80122C20;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80122C20 => {
                cyc += 2;
                p.r[31] = 0x80122C28;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80122C28 => {
                cyc += 2;
                p.r[31] = 0x80122C30;
                p.r[4] = p.r[2].wrapping_sub(p.r[17]);
                p.cycles = cyc; p.pc = 0x801553C8; return;
            }
            0x80122C30 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80122C18 } else { 0x80122C44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80122C44 => {
                cyc += 2;
                p.r[31] = 0x80122C4C;
                p.cycles = cyc; p.pc = 0x80155214; return;
            }
            0x80122C4C => {
                cyc += 2;
                p.r[31] = 0x80122C54;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80122C54 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == 0u32;
                p.r[17] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80122B78; return; }
                cur_pc = 0x80122C64;
            }
            0x80122C64 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000D70));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122C80 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[31] = 0x80122CA4;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80122CA4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122CB4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[31] = 0x80122CD8;
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80122CD8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122CE8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80122D58 } else { 0x80122D0C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122d0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122D0C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122D20;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80123DDC; return;
            }
            0x80122D20 => {
                cyc += 14;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                p.r[31] = 0x80122D58;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80122D58 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000002;
                cur_pc = if b_taken { 0x80122D9C } else { 0x80122D68 };
            }
            0x80122D68 => {
                cyc += 5;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[31] = 0x80122D7C;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x80122D7C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80122D88;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x80122D88 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80122DC0;
            }
            0x80122D9C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80122DC0 } else { 0x80122DAC };
            }
            0x80122DAC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                cur_pc = 0x80122DC0;
            }
            0x80122DC0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122DD8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122E90 } else { 0x80122DFC };
            }
            0x80122DFC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122E10;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80123DB0; return;
            }
            0x80122E10 => {
                cyc += 14;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3];
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[8] = p.r[7].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                cur_pc = if b_taken { 0x80122E4C } else { 0x80122E48 };
            }
            0x80122E48 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x80122E4C;
            }
            0x80122E4C => {
                cyc += 5;
                p.r[4] = p.r[6];
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2] << 12;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[5] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x80122E64 } else { 0x80122E60 };
            }
            0x80122E60 => {
                cyc += 1;
                p.r[4] = p.r[6].wrapping_add(0x00000FFF);
                cur_pc = 0x80122E64;
            }
            0x80122E64 => {
                cyc += 5;
                p.r[7] = p.r[8];
                p.r[2] = ((p.r[4] as i32) >> 12) as u32;
                p.r[2] = p.r[2] << 12;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x80122E7C } else { 0x80122E78 };
            }
            0x80122E78 => {
                cyc += 1;
                p.r[7] = p.r[8].wrapping_add(0x00000FFF);
                cur_pc = 0x80122E7C;
            }
            0x80122E7C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.r[7] = p.r[7] << 12;
                p.r[31] = 0x80122E90;
                p.r[7] = p.r[8].wrapping_sub(p.r[7]);
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80122E90 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000002;
                cur_pc = if b_taken { 0x80122ED4 } else { 0x80122EA0 };
            }
            0x80122EA0 => {
                cyc += 5;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[31] = 0x80122EB4;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x80122EB4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80122EC0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x80122EC0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.cycles = cyc; p.pc = 0x80122EF8; return;
            }
            0x80122ED4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80122EF8; return; }
                cur_pc = 0x80122EE4;
            }
            0x80122EE4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.cycles = cyc; p.pc = 0x80122EF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122ef8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80122EF8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80122F10 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80122FDC } else { 0x80122F34 };
            }
            0x80122F34 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122F48;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80123DDC; return;
            }
            0x80122F48 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x0000001C);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80122F5C;
                p.r[7] = p.r[29].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x80123DB0; return;
            }
            0x80122F5C => {
                cyc += 26;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[11] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[12] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r[7].wrapping_add(p.r[9]);
                p.r[8] = p.r[8].wrapping_add(p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[8]);
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.r[3] = p.r[3].wrapping_add(p.r[11]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80122FC4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80122FC4 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[31] = 0x80122FDC;
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80122FDC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000002;
                cur_pc = if b_taken { 0x80123020 } else { 0x80122FEC };
            }
            0x80122FEC => {
                cyc += 5;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[31] = 0x80123000;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x80123000 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012300C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x8012300C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80123044;
            }
            0x80123020 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80123044 } else { 0x80123030 };
            }
            0x80123030 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                cur_pc = 0x80123044;
            }
            0x80123044 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012305C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[31] = 0x8012307C;
                p.cycles = cyc; p.pc = 0x80123F34; return;
            }
            0x8012307C => {
                cyc += 6;
                p.r[4] = p.r[2];
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x801232D4; return; }
                cur_pc = 0x80123094;
            }
            0x80123094 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x801231A0; return; }
                cur_pc = 0x801230A4;
            }
            0x801230A4 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801230C0 } else { 0x801230B0 };
            }
            0x801230B0 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801230D4 } else { 0x801230B8 };
            }
            0x801230B8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801232D4; return;
            }
            0x801230C0 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80123210; return; }
                cur_pc = 0x801230CC;
            }
            0x801230CC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801232D4; return;
            }
            0x801230D4 => {
                cyc += 9;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801230FC } else { 0x801230F8 };
            }
            0x801230F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801230F8); return;
            }
            0x801230FC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80123114 } else { 0x80123108 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123108(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123108 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80123114 } else { 0x80123110 };
            }
            0x80123110 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123110); return;
            }
            0x80123114 => {
                cyc += 7;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801232D4; return; }
                cur_pc = 0x80123130;
            }
            0x80123130 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80123144;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123144 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801232D4; return; }
                cur_pc = 0x8012314C;
            }
            0x8012314C => {
                cyc += 9;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80123174 } else { 0x80123170 };
            }
            0x80123170 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123170); return;
            }
            0x80123174 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8012318C } else { 0x80123180 };
            }
            0x80123180 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8012318C } else { 0x80123188 };
            }
            0x80123188 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123188); return;
            }
            0x8012318C => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                cur_pc = 0x80123130;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801231A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801231C8 } else { 0x801231B0 };
            }
            0x801231B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                let j_tgt = p.r[2];
                p.r[31] = 0x801231C0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801231C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801232D4; return; }
                cur_pc = 0x801231C8;
            }
            0x801231C8 => {
                cyc += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801231E4 } else { 0x801231E0 };
            }
            0x801231E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801231E0); return;
            }
            0x801231E4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801231FC } else { 0x801231F0 };
            }
            0x801231F0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801231FC } else { 0x801231F8 };
            }
            0x801231F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801231F8); return;
            }
            0x801231FC => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x801232D4; return;
            }
            0x80123210 => {
                cyc += 2;
                p.r[31] = 0x80123218;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80123218 => {
                cyc += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80123234 } else { 0x80123230 };
            }
            0x80123230 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123230); return;
            }
            0x80123234 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8012324C } else { 0x80123240 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123240(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123240 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8012324C } else { 0x80123248 };
            }
            0x80123248 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123248); return;
            }
            0x8012324C => {
                cyc += 7;
                p.r[2] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801232D4 } else { 0x80123268 };
            }
            0x80123268 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8012327C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012327C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801232D4 } else { 0x80123284 };
            }
            0x80123284 => {
                cyc += 2;
                p.r[31] = 0x8012328C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012328C => {
                cyc += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801232A8 } else { 0x801232A4 };
            }
            0x801232A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801232A4); return;
            }
            0x801232A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801232C0 } else { 0x801232B4 };
            }
            0x801232B4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x801232C0 } else { 0x801232BC };
            }
            0x801232BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801232BC); return;
            }
            0x801232C0 => {
                cyc += 5;
                p.r[2] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                cur_pc = 0x80123268;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801232D4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801232EC => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x0000002C), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012341C; return; }
                cur_pc = 0x8012332C;
            }
            0x8012332C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF4D4));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123350 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80123380 } else { 0x80123368 };
            }
            0x80123368 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012338C } else { 0x80123380 };
            }
            0x80123380 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000D70), 0u32);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            0x8012338C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[31] = 0x801233A8;
                p.cycles = cyc; p.pc = 0x80123D98; return;
            }
            0x801233A8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            0x801233BC => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D5C));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            0x801233D8 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D60));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            0x801233F4 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D64));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            0x80123410 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[2].wrapping_add(0x00000D70), 0u32);
                p.cycles = cyc; p.pc = 0x8012341C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012341c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012341C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123430 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80123444;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x80123444 => {
                cyc += 7;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000006;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123460;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123460 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80123478 } else { 0x8012346C };
            }
            0x8012346C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80123478;
            }
            0x80123478 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000003;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012348C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012348C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000A;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x80123498;
            }
            0x80123498 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000002;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801234AC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000009;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x801234B8;
            }
            0x801234B8 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234CC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801234CC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x801234D8;
            }
            0x801234D8 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000001;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234EC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801234EC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x801234F8;
            }
            0x801234F8 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000008;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012350C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012350C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x80123518;
            }
            0x80123518 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000A;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012352C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012352C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000E;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x80123538;
            }
            0x80123538 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000B;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80123550;
                p.r[5] = p.r[5] << 1;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123550 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x8012355C;
            }
            0x8012355C => {
                cyc += 6;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000C;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80123574;
                p.r[5] = p.r[5] << 1;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123574 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000F;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x80123580;
            }
            0x80123580 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000D;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123594;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123594 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                if b_taken { p.cycles = cyc; p.pc = 0x80123660; return; }
                cur_pc = 0x801235A0;
            }
            0x801235A0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235B4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801235b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801235B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000F;
                cur_pc = if b_taken { 0x80123660 } else { 0x801235C0 };
            }
            0x801235C0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x0000000F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235D4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801235D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x80123660 } else { 0x801235E0 };
            }
            0x801235E0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000014;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235F4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801235F4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000B;
                cur_pc = if b_taken { 0x80123660 } else { 0x80123600 };
            }
            0x80123600 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000015;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123614;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123614 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x80123660 } else { 0x80123620 };
            }
            0x80123620 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000011;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123634;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123634 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x80123660 } else { 0x80123640 };
            }
            0x80123640 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000010;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123654;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80123654 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80123664 } else { 0x80123660 };
            }
            0x80123660 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x80123664;
            }
            0x80123664 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80123690 } else { 0x80123674 };
            }
            0x80123674 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123680;
                p.cycles = cyc; p.pc = 0x80123CD8; return;
            }
            0x80123680 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80123690;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x80123690 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801236D0 } else { 0x801236A0 };
            }
            0x801236A0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000002;
                p.r[31] = 0x801236B0;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x801236B0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801236BC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x801236BC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x801236F4;
            }
            0x801236D0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801236F4 } else { 0x801236E0 };
            }
            0x801236E0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x801236F4;
            }
            0x801236F4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123708 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012371C;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8012371C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80123730;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123730(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123730 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80123758 } else { 0x8012373C };
            }
            0x8012373C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123748;
                p.cycles = cyc; p.pc = 0x80123CD8; return;
            }
            0x80123748 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[2];
                cur_pc = 0x80123774;
            }
            0x80123758 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012379C } else { 0x80123768 };
            }
            0x80123768 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[16];
                cur_pc = 0x80123774;
            }
            0x80123774 => {
                cyc += 2;
                p.r[31] = 0x8012377C;
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x8012377C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123788;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x80123788 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x801237C0;
            }
            0x8012379C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801237C0 } else { 0x801237AC };
            }
            0x801237AC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x801237C0;
            }
            0x801237C0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801237D4 => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF484;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF384;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[7]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012381C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123828 => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF484;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF394;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[7]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123870 => {
                cyc += 14;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF484;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF3A4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801238A8 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x801238C4;
                p.cycles = cyc; p.pc = 0x80123D8C; return;
            }
            0x801238C4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801238D4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x801238E8;
                p.cycles = cyc; p.pc = 0x80123CF4; return;
            }
            0x801238E8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801238F8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x8012390C;
                p.cycles = cyc; p.pc = 0x80123D44; return;
            }
            0x8012390C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012391C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123938;
                p.cycles = cyc; p.pc = 0x80123CCC; return;
            }
            0x80123938 => {
                cyc += 2;
                p.r[31] = 0x80123940;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80123F6C; return;
            }
            0x80123940 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x8012394C;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012394c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012394C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123960 => {
                cyc += 27;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF494;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF3F4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[9]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801239CC => {
                cyc += 21;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF494;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF404;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123A20 => {
                cyc += 21;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF494;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF414;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123A74 => {
                cyc += 21;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF494;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF424;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123AC8 => {
                cyc += 21;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF494;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF434;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123B1C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80123B30;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80123B30 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123B40 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80123B54;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80123B54 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123B64 => {
                cyc += 22;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4B4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4A4;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF464;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123BBC => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80123C58 } else { 0x80123BDC };
            }
            0x80123BDC => {
                cyc += 17;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80123C20;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123C20 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80123C2C;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x80123C2C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80123C58;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123C58 => {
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

pub fn f_80123c6c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123C6C => {
                cyc += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123C80 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123C8C => {
                cyc += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000064));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CA0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CAC => {
                cyc += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000040));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CC0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CCC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CD8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123CF4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x80123D18 } else { 0x80123D14 };
            }
            0x80123D14 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123D14); return;
            }
            0x80123D18 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80123D30 } else { 0x80123D24 };
            }
            0x80123D24 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80123D30 } else { 0x80123D2C };
            }
            0x80123D2C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123D2C); return;
            }
            0x80123D30 => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123D44 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80123D60 } else { 0x80123D5C };
            }
            0x80123D5C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123D5C); return;
            }
            0x80123D60 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80123D78 } else { 0x80123D6C };
            }
            0x80123D6C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80123D78 } else { 0x80123D74 };
            }
            0x80123D74 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80123D74); return;
            }
            0x80123D78 => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123D8C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123D98 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123DA4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123DB0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123ddc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123DDC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.w32(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E08 => {
                cyc += 5;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[7]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E1C => {
                cyc += 5;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[7]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E30 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E3C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E48 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E5C => {
                cyc += 3;
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E68 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E74 => {
                cyc += 3;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E80 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E8C => {
                cyc += 3;
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123E98 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80123EB8;
                p.r[5] = p.r[5] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80123F58; return;
            }
            0x80123EB8 => {
                cyc += 31;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF4C4;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[16];
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F34 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F40 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F4C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F58 => {
                cyc += 5;
                p.r[2] = p.r[4];
                p.w16(p.r[2], p.r[5] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F6C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80123F78 => {
                cyc += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF0);
                p.r[2] = if p.r[2] < 0x00000180 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFA);
                if b_taken { p.cycles = cyc; p.pc = 0x80123FC8; return; }
                cur_pc = 0x80123F88;
            }
            0x80123F88 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF9);
                cur_pc = if b_taken { 0x80123FA4 } else { 0x80123F94 };
            }
            0x80123F94 => {
                cyc += 4;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F5E4;
                p.r[2] = ((p.r[5] as i32) >> 4) as u32;
                cur_pc = 0x80123FBC;
            }
            0x80123FA4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000002B1;
                if b_taken { p.cycles = cyc; p.pc = 0x80123FCC; return; }
                cur_pc = 0x80123FB0;
            }
            0x80123FB0 => {
                cyc += 3;
                p.r[2] = ((p.r[5] as i32) >> 4) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018F624;
                cur_pc = 0x80123FBC;
            }
            0x80123FBC => {
                cyc += 3;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                p.cycles = cyc; p.pc = 0x80123FC8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123fc8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80123FC8 => {
                cyc += 1;
                p.r[2] = 0x000002B1;
                cur_pc = 0x80123FCC;
            }
            0x80123FCC => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 690 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012415C; return; }
                cur_pc = 0x80123FD4;
            }
            0x80123FD4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 518 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124054; return; }
                cur_pc = 0x80123FDC;
            }
            0x80123FDC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 516 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012400C; return; }
                cur_pc = 0x80123FE4;
            }
            0x80123FE4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 500 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80124134; return; }
                cur_pc = 0x80123FEC;
            }
            0x80123FEC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[5] as i32) < 511 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8012437C; return; }
                cur_pc = 0x80123FF4;
            }
            0x80123FF4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000202;
                if b_taken { p.cycles = cyc; p.pc = 0x80124234; return; }
                cur_pc = 0x80123FFC;
            }
            0x80123FFC => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x80124134 } else { 0x80124004 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

