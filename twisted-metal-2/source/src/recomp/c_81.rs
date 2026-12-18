// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015233C {
        if v_pc >= 0x80151864 && v_pc <= 0x80151994 { f_80151864(p); return; }
        if v_pc >= 0x8015199C && v_pc <= 0x80151B20 { f_8015199c(p); return; }
        if v_pc >= 0x80151B44 && v_pc <= 0x80151C64 { f_80151b44(p); return; }
        if v_pc >= 0x80151C6C && v_pc <= 0x80151D84 { f_80151c6c(p); return; }
        if v_pc >= 0x80151D8C && v_pc <= 0x80151ECC { f_80151d8c(p); return; }
        if v_pc >= 0x80151ED8 && v_pc <= 0x8015200C { f_80151ed8(p); return; }
        if v_pc >= 0x80152020 && v_pc <= 0x80152110 { f_80152020(p); return; }
        if v_pc >= 0x80152118 && v_pc <= 0x80152334 { f_80152118(p); return; }
    } else {
        if v_pc >= 0x8015233C && v_pc <= 0x80152490 { f_8015233c(p); return; }
        if v_pc >= 0x8015249C && v_pc <= 0x80152614 { f_8015249c(p); return; }
        if v_pc >= 0x80152630 && v_pc <= 0x80152840 { f_80152630(p); return; }
        if v_pc >= 0x8015285C && v_pc <= 0x801529AC { f_8015285c(p); return; }
        if v_pc >= 0x801529B8 && v_pc <= 0x80152B04 { f_801529b8(p); return; }
        if v_pc >= 0x80152B10 && v_pc <= 0x80152C24 { f_80152b10(p); return; }
        if v_pc >= 0x80152CE4 && v_pc <= 0x80152FA4 { f_80152ce4(p); return; }
        if v_pc >= 0x80152FAC && v_pc <= 0x801531D0 { f_80152fac(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80151864(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151864 => {
                p.cycles += 2;
                p.pc = 0x801518BC;
            }
            0x8015186C => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015189C } else { 0x80151874 };
            }
            0x80151874 => {
                p.cycles += 3;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004E6C);
                p.pc = 0x80151880;
            }
            0x80151880 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == p.r[5];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801518BC } else { 0x80151890 };
            }
            0x80151890 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80151880 } else { 0x8015189C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015189C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003FC));
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004E6C);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000003FC), p.r[2]);
                p.pc = 0x801518BC;
            }
            0x801518BC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801518CC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000400), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801518D8 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000400), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801518E8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801519C8 } else { 0x80151908 };
                if b_taken { return; }
            }
            0x80151908 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E8));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801519C8 } else { 0x80151934 };
                if b_taken { return; }
            }
            0x80151934 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151954 } else { 0x80151944 };
            }
            0x80151944 => {
                p.cycles += 2;
                p.r[31] = 0x8015194C;
                p.pc = 0x801519DC;
                return;
            }
            0x8015194C => {
                p.cycles += 2;
                p.pc = 0x801519B8;
                return;
            }
            0x80151954 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80151978 } else { 0x80151968 };
            }
            0x80151968 => {
                p.cycles += 2;
                p.r[31] = 0x80151970;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151ACC;
                return;
            }
            0x80151970 => {
                p.cycles += 2;
                p.pc = 0x801519B8;
                return;
            }
            0x80151978 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8015199C } else { 0x8015198C };
                if b_taken { return; }
            }
            0x8015198C => {
                p.cycles += 2;
                p.r[31] = 0x80151994;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151BC4;
                return;
            }
            0x80151994 => {
                p.cycles += 2;
                p.pc = 0x801519B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015199c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015199C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801519B8 } else { 0x801519B0 };
            }
            0x801519B0 => {
                p.cycles += 2;
                p.r[31] = 0x801519B8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80151CB8;
                return;
            }
            0x801519B8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000010), p.r[3] as u8);
                p.pc = 0x801519C8;
            }
            0x801519C8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801519DC => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151AB8 } else { 0x80151A18 };
            }
            0x80151A18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151A30 } else { 0x80151A28 };
            }
            0x80151A28 => {
                p.cycles += 2;
                p.r[31] = 0x80151A30;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80151DF4;
                return;
            }
            0x80151A30 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151A68 } else { 0x80151A5C };
            }
            0x80151A5C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.pc = 0x80151A68;
            }
            0x80151A68 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151A9C } else { 0x80151A78 };
            }
            0x80151A78 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80151A9C } else { 0x80151A8C };
            }
            0x80151A8C => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151A9C;
                p.pc = 0x80151F90;
                return;
            }
            0x80151A9C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80151AB4 } else { 0x80151AAC };
            }
            0x80151AAC => {
                p.cycles += 2;
                p.r[31] = 0x80151AB4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80151DF4;
                return;
            }
            0x80151AB4 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.pc = 0x80151AB8;
            }
            0x80151AB8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151ACC => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151BB0 } else { 0x80151B08 };
                if b_taken { return; }
            }
            0x80151B08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151B20 } else { 0x80151B18 };
            }
            0x80151B18 => {
                p.cycles += 2;
                p.r[31] = 0x80151B20;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80151DF4;
                return;
            }
            0x80151B20 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80151B4C } else { 0x80151B44 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151b44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151B44 => {
                p.cycles += 2;
                p.r[31] = 0x80151B4C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80151DF4;
                return;
            }
            0x80151B4C => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x80151B74 } else { 0x80151B60 };
            }
            0x80151B60 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80151B78 } else { 0x80151B74 };
            }
            0x80151B74 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.pc = 0x80151B78;
            }
            0x80151B78 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151BAC } else { 0x80151B88 };
            }
            0x80151B88 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80151BAC } else { 0x80151B9C };
            }
            0x80151B9C => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151BAC;
                p.pc = 0x80151F90;
                return;
            }
            0x80151BAC => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.pc = 0x80151BB0;
            }
            0x80151BB0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151BC4 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151CA4 } else { 0x80151C00 };
                if b_taken { return; }
            }
            0x80151C00 => {
                p.cycles += 2;
                p.r[31] = 0x80151C08;
                p.pc = 0x80138888;
                return;
            }
            0x80151C08 => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80151C24 } else { 0x80151C20 };
            }
            0x80151C20 => {
                p.cycles += 1;
                p.on_break(0x80151C20);
                return;
            }
            0x80151C24 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80151C3C } else { 0x80151C30 };
            }
            0x80151C30 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80151C3C } else { 0x80151C38 };
            }
            0x80151C38 => {
                p.cycles += 1;
                p.on_break(0x80151C38);
                return;
            }
            0x80151C3C => {
                p.cycles += 7;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80151C60 } else { 0x80151C58 };
            }
            0x80151C58 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80151C64;
            }
            0x80151C60 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80151C64;
            }
            0x80151C64 => {
                p.cycles += 2;
                p.r[31] = 0x80151C6C;
                p.pc = 0x80151DF4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151c6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151C6C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151CA0 } else { 0x80151C7C };
            }
            0x80151C7C => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80151CA0 } else { 0x80151C90 };
            }
            0x80151C90 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80151CA0;
                p.pc = 0x80151F90;
                return;
            }
            0x80151CA0 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.pc = 0x80151CA4;
            }
            0x80151CA4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151CB8 => {
                p.cycles += 18;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000734));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151DD4 } else { 0x80151D00 };
                if b_taken { return; }
            }
            0x80151D00 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.r[19] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80151D30 } else { 0x80151D18 };
            }
            0x80151D18 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.pc = 0x80151D1C;
            }
            0x80151D1C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x80151D1C } else { 0x80151D2C };
                if p.cycles >= p.next_event { return; }
            }
            0x80151D2C => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_sub(p.r[3]);
                p.pc = 0x80151D30;
            }
            0x80151D30 => {
                p.cycles += 2;
                p.r[31] = 0x80151D38;
                p.pc = 0x80138888;
                return;
            }
            0x80151D38 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x80151D4C } else { 0x80151D48 };
            }
            0x80151D48 => {
                p.cycles += 1;
                p.on_break(0x80151D48);
                return;
            }
            0x80151D4C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80151D64 } else { 0x80151D58 };
            }
            0x80151D58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80151D64 } else { 0x80151D60 };
            }
            0x80151D60 => {
                p.cycles += 1;
                p.on_break(0x80151D60);
                return;
            }
            0x80151D64 => {
                p.cycles += 3;
                p.r[5] = p.hi;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80151D9C } else { 0x80151D70 };
                if b_taken { return; }
            }
            0x80151D70 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_sub(p.r[3]);
                p.pc = 0x80151D74;
            }
            0x80151D74 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151D8C } else { 0x80151D84 };
                if b_taken { return; }
            }
            0x80151D84 => {
                p.cycles += 2;
                p.r[19] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x80151D9C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151d8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151D8C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x80151D74 } else { 0x80151D9C };
                if b_taken { return; }
            }
            0x80151D9C => {
                p.cycles += 5;
                p.w8(p.r[18].wrapping_add(0x0000000C), p.r[19] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151DD4 } else { 0x80151DB0 };
            }
            0x80151DB0 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80151DD4 } else { 0x80151DC4 };
            }
            0x80151DC4 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000001C));
                p.r[31] = 0x80151DD4;
                p.pc = 0x80151F90;
                return;
            }
            0x80151DD4 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151DF4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[5] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80151E84 } else { 0x80151E08 };
            }
            0x80151E08 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151E78 } else { 0x80151E24 };
            }
            0x80151E24 => {
                p.cycles += 2;
                p.r[31] = 0x80151E2C;
                p.pc = 0x80138888;
                return;
            }
            0x80151E2C => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80151E50 } else { 0x80151E4C };
            }
            0x80151E4C => {
                p.cycles += 1;
                p.on_break(0x80151E4C);
                return;
            }
            0x80151E50 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80151E68 } else { 0x80151E5C };
            }
            0x80151E5C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80151E68 } else { 0x80151E64 };
            }
            0x80151E64 => {
                p.cycles += 1;
                p.on_break(0x80151E64);
                return;
            }
            0x80151E68 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80151EF8;
                return;
            }
            0x80151E78 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.pc = 0x80151EF8;
                return;
            }
            0x80151E84 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80151EF4 } else { 0x80151EA0 };
                if b_taken { return; }
            }
            0x80151EA0 => {
                p.cycles += 2;
                p.r[31] = 0x80151EA8;
                p.pc = 0x80138888;
                return;
            }
            0x80151EA8 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80151ECC } else { 0x80151EC8 };
            }
            0x80151EC8 => {
                p.cycles += 1;
                p.on_break(0x80151EC8);
                return;
            }
            0x80151ECC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80151EE4 } else { 0x80151ED8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80151ed8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80151ED8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80151EE4 } else { 0x80151EE0 };
            }
            0x80151EE0 => {
                p.cycles += 1;
                p.on_break(0x80151EE0);
                return;
            }
            0x80151EE4 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80151EF8;
            }
            0x80151EF4 => {
                p.cycles += 1;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.pc = 0x80151EF8;
            }
            0x80151EF8 => {
                p.cycles += 7;
                                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151F14 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80151F80 } else { 0x80151F20 };
            }
            0x80151F20 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[5] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151F80 } else { 0x80151F34 };
            }
            0x80151F34 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80151F80 } else { 0x80151F48 };
            }
            0x80151F48 => {
                p.cycles += 5;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[5] as u8);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80151F80 } else { 0x80151F5C };
            }
            0x80151F5C => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80151F80 } else { 0x80151F70 };
            }
            0x80151F70 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80151F80;
                p.pc = 0x80151F90;
                return;
            }
            0x80151F80 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80151F90 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x801520D0 } else { 0x80151FB8 };
                if b_taken { return; }
            }
            0x80151FB8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80151FD0 } else { 0x80151FC0 };
            }
            0x80151FC0 => {
                p.cycles += 4;
                p.w16(p.r[4].wrapping_add(0x0000000E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x0000000C), 0u32 as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
                return;
            }
            0x80151FD0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80152074 } else { 0x80151FDC };
                if b_taken { return; }
            }
            0x80151FDC => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015200C } else { 0x80151FFC };
            }
            0x80151FFC => {
                p.cycles += 2;
                p.r[31] = 0x80152004;
                p.pc = 0x801519DC;
                return;
            }
            0x80152004 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
                return;
            }
            0x8015200C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x80152030 } else { 0x80152020 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152020(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152020 => {
                p.cycles += 2;
                p.r[31] = 0x80152028;
                p.pc = 0x80151ACC;
                return;
            }
            0x80152028 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
            }
            0x80152030 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80152054 } else { 0x80152044 };
            }
            0x80152044 => {
                p.cycles += 2;
                p.r[31] = 0x8015204C;
                p.pc = 0x80151BC4;
                return;
            }
            0x8015204C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
            }
            0x80152054 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80152094 } else { 0x80152064 };
            }
            0x80152064 => {
                p.cycles += 2;
                p.r[31] = 0x8015206C;
                p.pc = 0x80151CB8;
                return;
            }
            0x8015206C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
            }
            0x80152074 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80152094 } else { 0x8015207C };
            }
            0x8015207C => {
                p.cycles += 6;
                p.w16(p.r[4].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152094;
            }
            0x80152094 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x8015217C } else { 0x8015209C };
                if b_taken { return; }
            }
            0x8015209C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015217C } else { 0x801520AC };
                if b_taken { return; }
            }
            0x801520AC => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015217C } else { 0x801520C0 };
                if b_taken { return; }
            }
            0x801520C0 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[17].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.pc = 0x80152174;
                return;
            }
            0x801520D0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8015217C } else { 0x801520E4 };
                if b_taken { return; }
            }
            0x801520E4 => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x801520F4 } else { 0x801520EC };
            }
            0x801520EC => {
                p.cycles += 2;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x801520F4;
            }
            0x801520F4 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80152110 } else { 0x801520FC };
            }
            0x801520FC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80152110;
            }
            0x80152110 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x80152148 } else { 0x80152118 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152118(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152118 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80152148 } else { 0x80152144 };
            }
            0x80152144 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x80152148;
            }
            0x80152148 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015217C } else { 0x80152158 };
            }
            0x80152158 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015217C } else { 0x8015216C };
            }
            0x8015216C => {
                p.cycles += 2;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.pc = 0x80152174;
            }
            0x80152174 => {
                p.cycles += 2;
                p.r[31] = 0x8015217C;
                p.pc = 0x80151F90;
                return;
            }
            0x8015217C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80152194 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000003E8), p.r[2]);
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003E4), p.r[2]);
                p.r[31] = 0x801521B4;
                p.pc = 0x8015531C;
                return;
            }
            0x801521B4 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[28].wrapping_add(0x00000734), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801521D0 => {
                p.cycles += 45;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = 0x801F0000;
                p.r[2] = p.r[2].wrapping_add(0x00005A90);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003D4));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000003F0));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003EC));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x000003E0));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFBA50);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00004DEC);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFEB18);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[3]);
                p.r[3] = 0x80200000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8AB8);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC810);
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002CD0);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x0000002C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002E0C);
                p.w32(p.r[2].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000044), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x0000470C);
                p.w32(p.r[2].wrapping_add(0x00000048), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80152284 => {
                p.cycles += 16;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[18] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801522C4;
                p.r[21] = p.r[2].wrapping_add(0x00000034);
                p.pc = 0x801562B8;
                return;
            }
            0x801522C4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32 | 0x1F4;
                p.pc = if b_taken { 0x801522D4 } else { 0x801522D0 };
            }
            0x801522D0 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.pc = 0x801522D4;
            }
            0x801522D4 => {
                p.cycles += 4;
                                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[31] = 0x801522E4;
                p.pc = 0x801521D0;
                return;
            }
            0x801522E4 => {
                p.cycles += 2;
                p.r[31] = 0x801522EC;
                p.pc = 0x801495F8;
                return;
            }
            0x801522EC => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80152334 } else { 0x80152300 };
            }
            0x80152300 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x8;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x80200000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8AB8);
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x80152324;
                p.r[5] = p.r[5].wrapping_add(0x0000002C);
                p.pc = 0x80151628;
                return;
            }
            0x80152324 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80152330;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x80152330 => {
                p.cycles += 1;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x80152334;
            }
            0x80152334 => {
                p.cycles += 2;
                p.r[17] = 0x801A0000;
                p.r[17] = p.r[17].wrapping_add(0x00004E1C);
                p.pc = 0x8015233C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015233c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015233C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801523AC } else { 0x8015234C };
            }
            0x8015234C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80152370 } else { 0x80152360 };
            }
            0x80152360 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80152370;
            }
            0x80152370 => {
                p.cycles += 2;
                p.r[31] = 0x80152378;
                p.pc = 0x801495F8;
                return;
            }
            0x80152378 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x8;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x80200000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8AB8);
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x801523A0;
                p.r[5] = p.r[5].wrapping_add(0x0000002C);
                p.pc = 0x80151628;
                return;
            }
            0x801523A0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x801523AC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x801523AC => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015233C } else { 0x801523BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801523BC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801523D4;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801563A0;
                return;
            }
            0x801523D4 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80152440 } else { 0x801523E0 };
            }
            0x801523E0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80152404 } else { 0x801523F4 };
            }
            0x801523F4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80152404;
            }
            0x80152404 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[5] = 0x80200000;
                p.r[5] = p.r[5].wrapping_add(0xFFFF8AB8);
                p.r[2] = p.r[2] << 5;
                p.r[31] = 0x80152424;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x801491E8;
                return;
            }
            0x80152424 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80152440;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x80152440 => {
                p.cycles += 2;
                p.r[31] = 0x80152448;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801562B8;
                return;
            }
            0x80152448 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32 | 0x3E8;
                p.pc = if b_taken { 0x80152458 } else { 0x80152454 };
            }
            0x80152454 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.pc = 0x80152458;
            }
            0x80152458 => {
                p.cycles += 8;
                                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D4));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015247C } else { 0x80152478 };
            }
            0x80152478 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                p.pc = 0x8015247C;
            }
            0x8015247C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003EC));
                                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x80152490;
                p.pc = 0x80149438;
                return;
            }
            0x80152490 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015252C } else { 0x8015249C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015249c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015249C => {
                p.cycles += 2;
                p.r[17] = 0x80200000;
                p.r[17] = p.r[17].wrapping_add(0xFFFF8AB8);
                p.pc = 0x801524A4;
            }
            0x801524A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015251C } else { 0x801524B4 };
            }
            0x801524B4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801524D8 } else { 0x801524C8 };
            }
            0x801524C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x801524D8;
            }
            0x801524D8 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[5] << 5;
                p.r[31] = 0x801524F0;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.pc = 0x801491E8;
                return;
            }
            0x801524F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000124));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015251C } else { 0x80152500 };
            }
            0x80152500 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x8015251C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801526CC;
                return;
            }
            0x8015251C => {
                p.cycles += 4;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000120));
                                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801524A4 } else { 0x8015252C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015252C => {
                p.cycles += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[4].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000730), p.r[2]);
                p.r[5] = p.r8(p.r[20].wrapping_add(0x00000027)) as u32;
                p.r[6] = p.r8(p.r[20].wrapping_add(0x00000026)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000024)) as u32;
                p.r[16] = p.r[20].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.r[31] = 0x80152560;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014215C;
                return;
            }
            0x80152560 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[5] = p.r8(p.r[20].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000024)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x8015257C;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.pc = 0x8014215C;
                return;
            }
            0x8015257C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[2] = 0x801F0000;
                p.r[2] = p.r[2].wrapping_add(0x00005A90);
                p.w32(p.r[3].wrapping_add(0x0000004C), p.r[2]);
                p.r[31] = 0x80152598;
                p.pc = 0x801562B8;
                return;
            }
            0x80152598 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801525B8 } else { 0x801525A4 };
            }
            0x801525A4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[3].wrapping_add(0x00000088), p.r[2]);
                p.pc = 0x801525C4;
            }
            0x801525B8 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[2].wrapping_add(0x00000088), 0u32);
                p.pc = 0x801525C4;
            }
            0x801525C4 => {
                p.cycles += 2;
                p.r[31] = 0x801525CC;
                p.pc = 0x80156860;
                return;
            }
            0x801525CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x801525E0 } else { 0x801525D4 };
            }
            0x801525D4 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.pc = 0x801525E8;
            }
            0x801525E0 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = 0u32 | 0x46;
                p.pc = 0x801525E8;
            }
            0x801525E8 => {
                p.cycles += 11;
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000730));
                p.r[5] = 0x801B0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC810);
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFEB18);
                p.r[2] = 0x80200000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8AB8);
                p.r[31] = 0x80152614;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800CDC54;
                return;
            }
            0x80152614 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000038));
                p.r[5] = 0x801F0000;
                p.r[5] = p.r[5].wrapping_add(0x00005A90);
                p.r[31] = 0x80152630;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80154690;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152630(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152630 => {
                p.cycles += 2;
                p.r[31] = 0x80152638;
                p.pc = 0x80151700;
                return;
            }
            0x80152638 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80152664 => {
                p.cycles += 3;
                p.r[3] = if p.r[15] < 0x00000020 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801526A4 } else { 0x80152670 };
            }
            0x80152670 => {
                p.cycles += 10;
                p.w32(p.r[25].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[25].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[25].wrapping_add(0x00000008), p.r[11]);
                p.w32(p.r[25].wrapping_add(0x0000000C), p.r[12]);
                p.w32(p.r[25].wrapping_add(0x00000010), p.r[13]);
                p.w32(p.r[25].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[25].wrapping_add(0x00000018), p.r[14]);
                p.r[3] = if p.r[15] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[25] = p.r[25].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x801526C4 } else { 0x80152698 };
            }
            0x80152698 => {
                p.cycles += 3;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFE4);
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801526C4;
            }
            0x801526A4 => {
                p.cycles += 8;
                p.w32(p.r[24].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[24].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[24].wrapping_add(0x00000008), p.r[11]);
                p.w32(p.r[24].wrapping_add(0x0000000C), p.r[12]);
                p.w32(p.r[24].wrapping_add(0x00000010), p.r[13]);
                p.w32(p.r[24].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[24].wrapping_add(0x00000018), p.r[14]);
                p.r[24] = p.r[24].wrapping_add(0x0000001C);
                p.pc = 0x801526C4;
            }
            0x801526C4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[15] = p.r[15].wrapping_add(0x00000001);
                p.pc = j_tgt;
                return;
            }
            0x801526CC => {
                p.cycles += 27;
                p.r[8] = 0x1F800000;
                p.w32(p.r[8].wrapping_add(0x0000004C), p.r[16]);
                p.w32(p.r[8].wrapping_add(0x00000050), p.r[17]);
                p.w32(p.r[8].wrapping_add(0x00000054), p.r[18]);
                p.w32(p.r[8].wrapping_add(0x00000058), p.r[19]);
                p.w32(p.r[8].wrapping_add(0x0000005C), p.r[20]);
                p.w32(p.r[8].wrapping_add(0x00000060), p.r[21]);
                p.w32(p.r[8].wrapping_add(0x00000064), p.r[22]);
                p.w32(p.r[8].wrapping_add(0x00000068), p.r[23]);
                p.w32(p.r[8].wrapping_add(0x0000006C), p.r[29]);
                p.w32(p.r[8].wrapping_add(0x00000070), p.r[28]);
                p.w32(p.r[8].wrapping_add(0x00000074), p.r[6]);
                p.w32(p.r[8].wrapping_add(0x00000078), p.r[7]);
                p.r[17] = p.r[8].wrapping_add(0u32);
                p.r[24] = p.r[17].wrapping_add(0x0000007C);
                p.r[25] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[4]);
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[20] = p.r[4].wrapping_add(0x00000020);
                p.r[19] = p.r[23] << 5;
                p.r[18] = p.r[18].wrapping_add(p.r[19]);
                p.r[21] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80152738;
            }
            0x80152738 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x80152754 } else { 0x80152740 };
            }
            0x80152740 => {
                p.cycles += 5;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[22]);
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = 0x80152738;
                if p.cycles >= p.next_event { return; }
            }
            0x80152754 => {
                p.cycles += 20;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = p.r[23] << 4;
                p.r[22] = p.r[18].wrapping_add(p.r[2]);
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.w32(p.r[22].wrapping_add(0x00000000), p.r[20]);
                p.w32(p.r[22].wrapping_add(0x00000004), p.r[21]);
                p.r[20] = p.r[4].wrapping_add(0x00000040);
                p.r[21] = p.r[4].wrapping_add(0x00000060);
                p.w32(p.r[22].wrapping_add(0x00000008), p.r[20]);
                p.w32(p.r[22].wrapping_add(0x0000000C), p.r[21]);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[9] = p.r[23].wrapping_add(0u32);
                p.r[10] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[14] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[15] = 0u32.wrapping_add(0u32);
                p.pc = 0x80152804;
            }
            0x801527A4 => {
                p.cycles += 3;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[15] as i32) < 0;
                p.r[18] = if p.r[15] < 0x00000020 { 1 } else { 0 };
                p.pc = if b_taken { 0x801527FC } else { 0x801527B0 };
            }
            0x801527B0 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x801527DC } else { 0x801527B8 };
            }
            0x801527B8 => {
                p.cycles += 9;
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFE4);
                p.r[8] = p.r32(p.r[24].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[24].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[24].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[24].wrapping_add(0x0000000C));
                p.r[13] = p.r32(p.r[24].wrapping_add(0x00000010));
                p.r[10] = p.r32(p.r[24].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[24].wrapping_add(0x00000018));
                p.pc = 0x801527FC;
            }
            0x801527DC => {
                p.cycles += 8;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFE4);
                p.r[8] = p.r32(p.r[25].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[25].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[25].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[25].wrapping_add(0x0000000C));
                p.r[13] = p.r32(p.r[25].wrapping_add(0x00000010));
                p.r[10] = p.r32(p.r[25].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[25].wrapping_add(0x00000018));
                p.pc = 0x801527FC;
            }
            0x801527FC => {
                p.cycles += 2;
                let b_taken = (p.r[15] as i32) < 0;
                p.pc = if b_taken { 0x80153348 } else { 0x80152804 };
                if b_taken { return; }
            }
            0x80152804 => {
                p.cycles += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[20] = if p.r[18] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r[18] << 2;
                p.pc = if b_taken { 0x801527A4 } else { 0x80152818 };
                if p.cycles >= p.next_event { return; }
            }
            0x80152818 => {
                p.cycles += 5;
                p.r[18] = p.r[19].wrapping_add(p.r[18]);
                p.r[18] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let j_tgt = p.r[18];
                p.pc = j_tgt;
                return;
            }
            0x8015282C => {
                p.cycles += 5;
                p.r[18] = (p.r16(p.r[8].wrapping_add(0x00000018)) as i16 as i32) as u32;
                                p.r[18] = p.r[18] & 0x2000;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801528E4 } else { 0x80152840 };
                if b_taken { return; }
            }
            0x80152840 => {
                p.cycles += 7;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000028));
                p.r[20] = p.r[8].wrapping_add(0x0000001C);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[18] = 0u32 | 0x1;
                let b_taken = p.r[4] != 0u32;
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.pc = if b_taken { 0x801528E4 } else { 0x8015285C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015285c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015285C => {
                p.cycles += 11;
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[21] = p.r[11].wrapping_add(p.r[21]);
                p.r[22] = p.r[12].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[23] = p.r[13].wrapping_add(p.r[23]);
                p.r[5] = p.r[9] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[31] = 0x80152888;
                p.pc = 0x8015338C;
                return;
            }
            0x80152888 => {
                p.cycles += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801528E0 } else { 0x80152894 };
            }
            0x80152894 => {
                p.cycles += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[20] = if (p.r[20] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801528E0 } else { 0x8015289C };
            }
            0x8015289C => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.pc = if b_taken { 0x801528E0 } else { 0x801528A4 };
            }
            0x801528A4 => {
                p.cycles += 3;
                                p.r[31] = 0x801528B0;
                p.pc = 0x8015338C;
                return;
            }
            0x801528B0 => {
                p.cycles += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801528E0 } else { 0x801528BC };
            }
            0x801528BC => {
                p.cycles += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.pc = if b_taken { 0x801528E0 } else { 0x801528C4 };
            }
            0x801528C4 => {
                p.cycles += 7;
                                p.r[5] = p.r[5] << (p.r[14] & 31);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[5] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x801528E4 } else { 0x801528E0 };
            }
            0x801528E0 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801528E4;
            }
            0x801528E4 => {
                p.cycles += 3;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x0000003C));
                let b_taken = p.r[18] == 0u32;
                p.r[20] = if (p.r[19] as i32) < 280 { 1 } else { 0 };
                p.pc = if b_taken { 0x801527A4 } else { 0x801528F0 };
                if b_taken { return; }
            }
            0x801528F0 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.pc = if b_taken { 0x801527A4 } else { 0x801528F8 };
                if b_taken { return; }
            }
            0x801528F8 => {
                p.cycles += 12;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[11]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[12]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[13]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[14]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[10]);
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x0000003C), p.r[19]);
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.pc = 0x801527A4;
                return;
            }
            0x80152928 => {
                p.cycles += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                                p.r[19] = p.r[18] & 0x2;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x801527A4 } else { 0x8015293C };
                if b_taken { return; }
            }
            0x8015293C => {
                p.cycles += 3;
                p.r[19] = p.r[18] & 0x4;
                let b_taken = p.r[19] != 0u32;
                p.r[18] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801529EC } else { 0x80152948 };
                if b_taken { return; }
            }
            0x80152948 => {
                p.cycles += 7;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[20] = p.r[8].wrapping_add(0x00000004);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[18] = 0u32 | 0x1;
                let b_taken = p.r[4] != 0u32;
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.pc = if b_taken { 0x801529EC } else { 0x80152964 };
                if b_taken { return; }
            }
            0x80152964 => {
                p.cycles += 11;
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[21] = p.r[11].wrapping_add(p.r[21]);
                p.r[22] = p.r[12].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[23] = p.r[13].wrapping_add(p.r[23]);
                p.r[5] = p.r[9] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[31] = 0x80152990;
                p.pc = 0x8015338C;
                return;
            }
            0x80152990 => {
                p.cycles += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801529E8 } else { 0x8015299C };
                if b_taken { return; }
            }
            0x8015299C => {
                p.cycles += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[20] = if (p.r[20] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801529E8 } else { 0x801529A4 };
                if b_taken { return; }
            }
            0x801529A4 => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.pc = if b_taken { 0x801529E8 } else { 0x801529AC };
                if b_taken { return; }
            }
            0x801529AC => {
                p.cycles += 3;
                                p.r[31] = 0x801529B8;
                p.pc = 0x8015338C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801529b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801529B8 => {
                p.cycles += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801529E8 } else { 0x801529C4 };
            }
            0x801529C4 => {
                p.cycles += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.pc = if b_taken { 0x801529E8 } else { 0x801529CC };
            }
            0x801529CC => {
                p.cycles += 7;
                                p.r[5] = p.r[5] << (p.r[14] & 31);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[5] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x801529EC } else { 0x801529E8 };
            }
            0x801529E8 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801529EC;
            }
            0x801529EC => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000014)) as u32;
                p.pc = if b_taken { 0x801527A4 } else { 0x801529F4 };
                if b_taken { return; }
            }
            0x801529F4 => {
                p.cycles += 1;
                p.r[19] = p.r[8].wrapping_add(0x00000018);
                p.pc = 0x801529F8;
            }
            0x801529F8 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x801527A4 } else { 0x80152A00 };
                if b_taken { return; }
            }
            0x80152A00 => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152A0C;
                p.pc = 0x80152664;
                return;
            }
            0x80152A0C => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x801529F8;
                if p.cycles >= p.next_event { return; }
            }
            0x80152A14 => {
                p.cycles += 23;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[18] = p.r[18].wrapping_add(p.r[11]);
                p.r[19] = p.r[19].wrapping_add(p.r[12]);
                p.r[20] = p.r[20].wrapping_add(p.r[13]);
                p.r[18] = ((p.r[18] as i32) >> (p.r[14] & 31)) as u32;
                p.r[19] = ((p.r[19] as i32) >> (p.r[14] & 31)) as u32;
                p.r[20] = ((p.r[20] as i32) >> (p.r[14] & 31)) as u32;
                p.gte.write_data(9, p.r[18]);
                p.gte.write_data(10, p.r[19]);
                p.gte.write_data(11, p.r[20]);
                p.gte.execute(0x4AA00428);
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[22] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[18] = p.gte.read_data(25);
                p.r[21] = p.gte.read_data(26);
                p.r[20] = p.gte.read_data(27);
                p.r[18] = p.r[18].wrapping_add(p.r[21]);
                p.r[18] = p.r[18].wrapping_add(p.r[20]);
                let b_taken = 0u32 == p.r[22];
                p.r[20] = p.r[8].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x80152A74 } else { 0x80152A70 };
            }
            0x80152A70 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x64;
                p.pc = 0x80152A74;
            }
            0x80152A74 => {
                p.cycles += 3;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[19] as i32) <= 0;
                p.pc = if b_taken { 0x80152AB4 } else { 0x80152A80 };
            }
            0x80152A80 => {
                p.cycles += 7;
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000000));
                                p.r[21] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[21] = if p.r[18] < p.r[21] { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80152A74 } else { 0x80152A9C };
                if p.cycles >= p.next_event { return; }
            }
            0x80152A9C => {
                p.cycles += 3;
                p.r[22] = if p.r[18] < p.r[22] { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                p.pc = if b_taken { 0x80152A74 } else { 0x80152AA8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80152AA8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[31] = 0x80152AB4;
                p.pc = 0x80152664;
                return;
            }
            0x80152AB4 => {
                p.cycles += 2;
                p.pc = 0x801527A4;
                return;
            }
            0x80152ABC => {
                p.cycles += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000013)) as u32;
                                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.pc = if b_taken { 0x801527A4 } else { 0x80152AD0 };
                if b_taken { return; }
            }
            0x80152AD0 => {
                p.cycles += 11;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[11] = p.r[11].wrapping_add(p.r[18]);
                p.r[12] = p.r[12].wrapping_add(p.r[19]);
                p.r[13] = p.r[13].wrapping_add(p.r[20]);
                p.r[19] = p.r[8].wrapping_add(0x00000014);
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[21]);
                p.r[10] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80152AFC;
            }
            0x80152AFC => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x801527A4 } else { 0x80152B04 };
                if b_taken { return; }
            }
            0x80152B04 => {
                p.cycles += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152B10;
                p.pc = 0x80152664;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152b10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152B10 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x80152AFC;
                return;
            }
            0x80152B18 => {
                p.cycles += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000027)) as u32;
                                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.pc = if b_taken { 0x801527A4 } else { 0x80152B2C };
                if b_taken { return; }
            }
            0x80152B2C => {
                p.cycles += 23;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[18] = p.r[11].wrapping_add(p.r[18]);
                p.r[19] = p.r[12].wrapping_add(p.r[19]);
                p.r[20] = p.r[13].wrapping_add(p.r[20]);
                p.r[21] = p.r[8].wrapping_add(0x00000004);
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[11] = (p.r16(p.r[21].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[11], p.r[18]);
                p.r[11] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[11] = p.r[22].wrapping_add(p.r[11]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[11] = p.r[11].wrapping_add(p.r[22]);
                let b_taken = (p.r[11] as i32) >= 0;
                p.pc = if b_taken { 0x80152B8C } else { 0x80152B88 };
            }
            0x80152B88 => {
                p.cycles += 1;
                p.r[11] = p.r[11].wrapping_add(0x00000FFF);
                p.pc = 0x80152B8C;
            }
            0x80152B8C => {
                p.cycles += 16;
                p.r[12] = (p.r16(p.r[21].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[11] = ((p.r[11] as i32) >> 12) as u32;
                p.op_mult(p.r[12], p.r[18]);
                p.r[12] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[12] = p.r[22].wrapping_add(p.r[12]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[12] = p.r[12].wrapping_add(p.r[22]);
                let b_taken = (p.r[12] as i32) >= 0;
                p.pc = if b_taken { 0x80152BD0 } else { 0x80152BCC };
            }
            0x80152BCC => {
                p.cycles += 1;
                p.r[12] = p.r[12].wrapping_add(0x00000FFF);
                p.pc = 0x80152BD0;
            }
            0x80152BD0 => {
                p.cycles += 16;
                p.r[13] = (p.r16(p.r[21].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[12] = ((p.r[12] as i32) >> 12) as u32;
                p.op_mult(p.r[13], p.r[18]);
                p.r[13] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[13] = p.r[22].wrapping_add(p.r[13]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[13] = p.r[13].wrapping_add(p.r[22]);
                let b_taken = (p.r[13] as i32) >= 0;
                p.pc = if b_taken { 0x80152C14 } else { 0x80152C10 };
            }
            0x80152C10 => {
                p.cycles += 1;
                p.r[13] = p.r[13].wrapping_add(0x00000FFF);
                p.pc = 0x80152C14;
            }
            0x80152C14 => {
                p.cycles += 4;
                p.r[13] = ((p.r[13] as i32) >> 12) as u32;
                p.r[18] = if (p.r[23] as i32) < 198 { 1 } else { 0 };
                let b_taken = p.r[18] == 0u32;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.pc = if b_taken { 0x80152F48 } else { 0x80152C24 };
                if b_taken { return; }
            }
            0x80152C24 => {
                p.cycles += 48;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[23]);
                p.r[7] = p.r[23] << 4;
                p.r[23] = p.r[23] << 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[19] = p.r[9] << 4;
                p.r[18] = p.r[3].wrapping_add(p.r[19]);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[20] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                p.r[4] = p.r16(p.r[21].wrapping_add(0x00000006)) as u32;
                p.gte.execute(0x4A486012);
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] | p.r[5];
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[22] as u16);
                p.gte.write_data(0, p.r[4]);
                p.gte.write_data(1, p.r[2]);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[22] as u16);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x0000000C)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000010)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.pc = 0x80152CE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152ce4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152CE4 => {
                p.cycles += 153;
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[20] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[6]);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[20] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                p.r[4] = p.r16(p.r[21].wrapping_add(0x00000006)) as u32;
                p.gte.execute(0x4A486012);
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] | p.r[5];
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[22] as u16);
                p.gte.write_data(0, p.r[4]);
                p.gte.write_data(1, p.r[2]);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[22] as u16);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x0000000C)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000010)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[20] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[6]);
                p.r[20] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                p.gte.execute(0x4A486012);
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[2] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[6]);
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[18].wrapping_add(0x0000000C));
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                p.gte.execute(0x4A486012);
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[2] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[6]);
                p.pc = 0x80152F48;
            }
            0x80152F48 => {
                p.cycles += 8;
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000026)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000028);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[21]);
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[10] = p.r[21].wrapping_add(0u32);
                p.r[9] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80152F68;
            }
            0x80152F68 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x801527A4 } else { 0x80152F70 };
                if b_taken { return; }
            }
            0x80152F70 => {
                p.cycles += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152F7C;
                p.pc = 0x80152664;
                return;
            }
            0x80152F7C => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x80152F68;
                if p.cycles >= p.next_event { return; }
            }
            0x80152F84 => {
                p.cycles += 8;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000010);
                p.r[18] = p.r[18] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[31] = 0x80152FA4;
                p.pc = 0x80152664;
                return;
            }
            0x80152FA4 => {
                p.cycles += 2;
                p.pc = 0x801527A4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152fac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80152FAC => {
                p.cycles += 4;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80153024 } else { 0x80152FBC };
            }
            0x80152FBC => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[13]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[14]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[15]);
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[24]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[25]);
                p.r[31] = 0x80152FF4;
                p.pc = 0x801518E8;
                return;
            }
            0x80152FF4 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[15] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[24] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[25] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.pc = 0x80153024;
            }
            0x80153024 => {
                p.cycles += 7;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000020);
                p.r[18] = p.r[18] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[31] = 0x80153040;
                p.pc = 0x80152664;
                return;
            }
            0x80153040 => {
                p.cycles += 2;
                p.pc = 0x801527A4;
                return;
            }
            0x80153048 => {
                p.cycles += 6;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801527A4 } else { 0x80153060 };
                if b_taken { return; }
            }
            0x80153060 => {
                p.cycles += 1;
                p.r[18] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.pc = 0x80153064;
            }
            0x80153064 => {
                p.cycles += 20;
                p.r[21] = 0u32.wrapping_sub(p.r[11]);
                p.r[22] = 0u32.wrapping_sub(p.r[12]);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[23] = 0u32.wrapping_sub(p.r[13]);
                p.r[3] = (p.r16(p.r[18].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[3], p.r[21]);
                p.r[3] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801530B8 } else { 0x801530B4 };
            }
            0x801530B4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x801530B8;
            }
            0x801530B8 => {
                p.cycles += 16;
                p.r[5] = (p.r16(p.r[18].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[5], p.r[21]);
                p.r[5] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[5] = p.r[7].wrapping_add(p.r[5]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x801530FC } else { 0x801530F8 };
            }
            0x801530F8 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x801530FC;
            }
            0x801530FC => {
                p.cycles += 16;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[6] = p.r[7].wrapping_add(p.r[6]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[7]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x80153140 } else { 0x8015313C };
            }
            0x8015313C => {
                p.cycles += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                p.pc = 0x80153140;
            }
            0x80153140 => {
                p.cycles += 7;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000014));
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000018));
                p.r[23] = p.r32(p.r[18].wrapping_add(0x0000001C));
                p.r[21] = p.r[3].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[5].wrapping_add(p.r[22]);
                p.pc = if b_taken { 0x801532A8 } else { 0x8015315C };
                if b_taken { return; }
            }
            0x8015315C => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = p.r[6].wrapping_add(p.r[23]);
                p.pc = if b_taken { 0x801532A8 } else { 0x80153164 };
                if b_taken { return; }
            }
            0x80153164 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFC);
                p.pc = if b_taken { 0x801532A8 } else { 0x8015316C };
                if b_taken { return; }
            }
            0x8015316C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000024);
                p.r[21] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x801532C0 } else { 0x80153180 };
                if b_taken { return; }
            }
            0x80153180 => {
                p.cycles += 19;
                p.r[21] = 0u32.wrapping_sub(p.r[11]);
                p.r[22] = 0u32.wrapping_sub(p.r[12]);
                p.r[23] = 0u32.wrapping_sub(p.r[13]);
                p.r[3] = (p.r16(p.r[18].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[3], p.r[21]);
                p.r[3] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801531D0 } else { 0x801531CC };
            }
            0x801531CC => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x801531D0;
            }
            0x801531D0 => {
                p.cycles += 16;
                p.r[5] = (p.r16(p.r[18].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[5], p.r[21]);
                p.r[5] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[5] = p.r[7].wrapping_add(p.r[5]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80153214 } else { 0x80153210 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

