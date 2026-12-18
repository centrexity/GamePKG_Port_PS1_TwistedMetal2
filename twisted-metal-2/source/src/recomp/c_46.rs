// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80128E04 {
        if v_pc < 0x801286B4 {
            if v_pc >= 0x80128024 && v_pc <= 0x801281A4 { f_80128024(p); return; }
            if v_pc >= 0x801281E4 && v_pc <= 0x801282B8 { f_801281e4(p); return; }
            if v_pc >= 0x801282C0 && v_pc <= 0x80128394 { f_801282c0(p); return; }
            if v_pc >= 0x801283A0 && v_pc <= 0x801285BC { f_801283a0(p); return; }
            if v_pc >= 0x801285D0 && v_pc <= 0x801286AC { f_801285d0(p); return; }
        } else {
            if v_pc >= 0x801286B4 && v_pc <= 0x801287C8 { f_801286b4(p); return; }
            if v_pc >= 0x801287D0 && v_pc <= 0x80128940 { f_801287d0(p); return; }
            if v_pc >= 0x80128948 && v_pc <= 0x80128AE8 { f_80128948(p); return; }
            if v_pc >= 0x80128AF0 && v_pc <= 0x80128BDC { f_80128af0(p); return; }
            if v_pc >= 0x80128BE4 && v_pc <= 0x80128D08 { f_80128be4(p); return; }
            if v_pc >= 0x80128D10 && v_pc <= 0x80128DFC { f_80128d10(p); return; }
        }
    } else {
        if v_pc < 0x80129654 {
            if v_pc >= 0x80128E04 && v_pc <= 0x80128FC4 { f_80128e04(p); return; }
            if v_pc >= 0x80128FE0 && v_pc <= 0x80129150 { f_80128fe0(p); return; }
            if v_pc >= 0x80129160 && v_pc <= 0x80129278 { f_80129160(p); return; }
            if v_pc >= 0x80129280 && v_pc <= 0x8012943C { f_80129280(p); return; }
            if v_pc >= 0x80129448 && v_pc <= 0x80129638 { f_80129448(p); return; }
        } else {
            if v_pc >= 0x80129654 && v_pc <= 0x80129774 { f_80129654(p); return; }
            if v_pc >= 0x8012977C && v_pc <= 0x80129904 { f_8012977c(p); return; }
            if v_pc >= 0x8012990C && v_pc <= 0x80129A3C { f_8012990c(p); return; }
            if v_pc >= 0x80129A48 && v_pc <= 0x80129BC8 { f_80129a48(p); return; }
            if v_pc >= 0x80129BEC && v_pc <= 0x80129E70 { f_80129bec(p); return; }
            if v_pc >= 0x80129EF8 && v_pc <= 0x80129FCC { f_80129ef8(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80128024(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80128024 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[4] = 0x000001FE;
                p.r[31] = 0x8012803C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8012803C => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000E04)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                cur_pc = 0x80128058;
            }
            0x80128058 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x801280DC } else { 0x80128060 };
            }
            0x80128060 => {
                cyc += 2;
                p.r[31] = 0x80128068;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80128068 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                cur_pc = if b_taken { 0x80128080 } else { 0x80128070 };
            }
            0x80128070 => {
                cyc += 2;
                p.r[31] = 0x80128078;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80128078 => {
                cyc += 2;
                cur_pc = 0x80128088;
            }
            0x80128080 => {
                cyc += 2;
                p.r[31] = 0x80128088;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80128088 => {
                cyc += 2;
                p.r[31] = 0x80128090;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80128090 => {
                cyc += 2;
                p.r[31] = 0x80128098;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80128098 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801280AC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801280AC => {
                cyc += 2;
                p.r[31] = 0x801280B4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801280B4 => {
                cyc += 2;
                p.r[31] = 0x801280BC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801280BC => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801280D0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801280D0 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.w8(p.r[19], 0u32 as u8);
                p.w8(p.r[20], p.r[2] as u8);
                cur_pc = 0x801280DC;
            }
            0x801280DC => {
                cyc += 9;
                p.r[20] = p.r[20].wrapping_add(0x0000002C);
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.r[2] = 0x80190000;
                p.r[2] = 0x80190E55;
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[22].wrapping_add(0x0000002C);
                if b_taken { p.cycles = cyc; p.pc = 0x80127E4C; return; }
                cur_pc = 0x80128100;
            }
            0x80128100 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128130 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128138 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128140 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128148 => {
                cyc += 4;
                p.r[6] = p.r[4];
                p.r[2] = 0x000001FA;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = 0x000001FB;
                cur_pc = if b_taken { 0x8012819C } else { 0x80128158 };
            }
            0x80128158 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001DC));
                p.r[4] = p.r32(p.r[5]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009D8), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009DC), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009E0), p.r[3]);
                p.r[2] = 0x000001FB;
                cur_pc = 0x8012819C;
            }
            0x8012819C => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801281E4; return; }
                cur_pc = 0x801281A4;
            }
            0x801281A4 => {
                cyc += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001E0));
                p.r[4] = p.r32(p.r[5]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009D8), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009DC), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009E0), p.r[3]);
                p.cycles = cyc; p.pc = 0x801281E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801281e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801281E4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801281EC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x80128208;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8016006C; return;
            }
            0x80128208 => {
                cyc += 3;
                p.r[16] = 0x00000001;
                p.r[18] = 0x000000E0;
                p.r[2] = 0x00000000;
                cur_pc = 0x80128214;
            }
            0x80128214 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x80128280 } else { 0x80128220 };
            }
            0x80128220 => {
                cyc += 3;
                p.r[2] = 0x00000006;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x80128280 } else { 0x8012822C };
            }
            0x8012822C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000011;
                cur_pc = if b_taken { 0x80128280 } else { 0x80128234 };
            }
            0x80128234 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000014;
                cur_pc = if b_taken { 0x80128280 } else { 0x8012823C };
            }
            0x8012823C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000027;
                cur_pc = if b_taken { 0x80128280 } else { 0x80128244 };
            }
            0x80128244 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000016;
                cur_pc = if b_taken { 0x80128280 } else { 0x8012824C };
            }
            0x8012824C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000021;
                cur_pc = if b_taken { 0x80128280 } else { 0x80128254 };
            }
            0x80128254 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000001E;
                cur_pc = if b_taken { 0x80128280 } else { 0x8012825C };
            }
            0x8012825C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000022;
                cur_pc = if b_taken { 0x80128280 } else { 0x80128264 };
            }
            0x80128264 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x80128280 } else { 0x8012826C };
            }
            0x8012826C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000003B;
                cur_pc = if b_taken { 0x80128280 } else { 0x80128274 };
            }
            0x80128274 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x80128288 } else { 0x8012827C };
            }
            0x8012827C => {
                cyc += 1;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                cur_pc = 0x80128280;
            }
            0x80128280 => {
                cyc += 2;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80128370; return;
            }
            0x80128288 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x80128290;
            }
            0x80128290 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000000E;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x80128298;
            }
            0x80128298 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x801282A0;
            }
            0x801282A0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000013;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x801282A8;
            }
            0x801282A8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000023;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x801282B0;
            }
            0x801282B0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000002B;
                if b_taken { p.cycles = cyc; p.pc = 0x801282E8; return; }
                cur_pc = 0x801282B8;
            }
            0x801282B8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000037;
                p.cycles = cyc; p.pc = if b_taken { 0x801282E8 } else { 0x801282C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801282c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801282C0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x801282E8 } else { 0x801282C8 };
            }
            0x801282C8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000003D;
                cur_pc = if b_taken { 0x801282E8 } else { 0x801282D0 };
            }
            0x801282D0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000031;
                cur_pc = if b_taken { 0x801282E8 } else { 0x801282D8 };
            }
            0x801282D8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000000B;
                cur_pc = if b_taken { 0x801282E8 } else { 0x801282E0 };
            }
            0x801282E0 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000018;
                cur_pc = if b_taken { 0x801282F4 } else { 0x801282E8 };
            }
            0x801282E8 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = 0x00000003;
                cur_pc = 0x80128370;
            }
            0x801282F4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x80128324 } else { 0x801282FC };
            }
            0x801282FC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000000F;
                cur_pc = if b_taken { 0x80128324 } else { 0x80128304 };
            }
            0x80128304 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80128324 } else { 0x8012830C };
            }
            0x8012830C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000001D;
                cur_pc = if b_taken { 0x80128324 } else { 0x80128314 };
            }
            0x80128314 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80128324 } else { 0x8012831C };
            }
            0x8012831C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000001F;
                cur_pc = if b_taken { 0x80128330 } else { 0x80128324 };
            }
            0x80128324 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = 0x00000004;
                cur_pc = 0x80128370;
            }
            0x80128330 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x80128344 } else { 0x80128338 };
            }
            0x80128338 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000338);
                p.r[5] = 0x00000005;
                cur_pc = 0x80128370;
            }
            0x80128344 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000001C;
                cur_pc = if b_taken { 0x80128358 } else { 0x8012834C };
            }
            0x8012834C => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000158);
                p.r[5] = 0x00000006;
                cur_pc = 0x80128370;
            }
            0x80128358 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x8012836C } else { 0x80128360 };
            }
            0x80128360 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x000002FC);
                p.r[5] = 0x00000007;
                cur_pc = 0x80128370;
            }
            0x8012836C => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x80128370;
            }
            0x80128370 => {
                cyc += 2;
                p.r[31] = 0x80128378;
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x80128378 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x80128214; return; }
                cur_pc = 0x80128388;
            }
            0x80128388 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000608);
                p.r[31] = 0x80128394;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x80128394 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000061C);
                p.r[31] = 0x801283A0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801283a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801283A0 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000630);
                p.r[31] = 0x801283AC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x801283AC => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000644);
                p.r[31] = 0x801283B8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x801283B8 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000658);
                p.r[31] = 0x801283C4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x801283C4 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000066C);
                p.r[31] = 0x801283D0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x801283D0 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000680);
                p.r[31] = 0x801283DC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8015E190; return;
            }
            0x801283DC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801283F8 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000014;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017F278;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80128420;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.cycles = cyc; p.pc = 0x801461C0; return;
            }
            0x80128420 => {
                cyc += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FD1E, p.r[2]);
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80128470 } else { 0x8012843C };
            }
            0x8012843C => {
                cyc += 1;
                p.r[18] = 0xFFFFFFFF;
                cur_pc = 0x80128440;
            }
            0x80128440 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                cur_pc = if b_taken { 0x80128470 } else { 0x80128448 };
            }
            0x80128448 => {
                cyc += 4;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017F278;
                p.r[31] = 0x80128458;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801461C0; return;
            }
            0x80128458 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FD1E, p.r[2]);
                let b_taken = p.r[2] == p.r[18];
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80128440 } else { 0x80128470 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80128470 => {
                cyc += 2;
                p.r[31] = 0x80128478;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801467A8; return;
            }
            0x80128478 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128494 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x801284CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8015F194; return;
            }
            0x801284CC => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80128524 } else { 0x801284D8 };
            }
            0x801284D8 => {
                cyc += 9;
                p.r[5] = p.r[17] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.r[5] = p.r[5] << 2;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0x80160000;
                p.r[2] = 0x801640DC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x801284FC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015F378; return;
            }
            0x801284FC => {
                cyc += 8;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.r[5] = p.r[16];
                p.r[6] = p.r[18];
                p.w32(p.r[5].wrapping_add(0x00000020), p.r[19]);
                p.w32(p.r[5].wrapping_add(0x00000024), p.r[20]);
                p.w32(p.r[5].wrapping_add(0x00000028), p.r[21]);
                p.r[31] = 0x8012851C;
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x8012851C => {
                cyc += 2;
                p.r[31] = 0x80128524;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D3908; return;
            }
            0x80128524 => {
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
            0x8012854C => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8012858C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8015F194; return;
            }
            0x8012858C => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x80128714; return; }
                cur_pc = 0x80128598;
            }
            0x80128598 => {
                cyc += 9;
                p.r[5] = p.r[17] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = 0x801640DC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = 0x00000000;
                p.r[31] = 0x801285BC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015F378; return;
            }
            0x801285BC => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[22]);
                let b_taken = p.r[21] != 0u32;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x80128660 } else { 0x801285D0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801285d0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801285D0 => {
                cyc += 3;
                p.r[2] = 0x00000009;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80128608 } else { 0x801285DC };
            }
            0x801285DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801285F4 } else { 0x801285E4 };
            }
            0x801285E4 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x80128628 } else { 0x801285EC };
            }
            0x801285EC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801286F4; return;
            }
            0x801285F4 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[17] == p.r[2];
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x80128644 } else { 0x80128600 };
            }
            0x80128600 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801286F4; return;
            }
            0x80128608 => {
                cyc += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.r[5] = p.r[16];
                p.r[31] = 0x80128618;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x80128618 => {
                cyc += 2;
                p.r[31] = 0x80128620;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38F0; return;
            }
            0x80128620 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128714; return;
            }
            0x80128628 => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.r[31] = 0x80128634;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x80128634 => {
                cyc += 2;
                p.r[31] = 0x8012863C;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38D8; return;
            }
            0x8012863C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128714; return;
            }
            0x80128644 => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.r[31] = 0x80128650;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x80128650 => {
                cyc += 2;
                p.r[31] = 0x80128658;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38C0; return;
            }
            0x80128658 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128714; return;
            }
            0x80128660 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = 0x00000009;
                if b_taken { p.cycles = cyc; p.pc = 0x80128714; return; }
                cur_pc = 0x80128668;
            }
            0x80128668 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012869C } else { 0x80128670 };
            }
            0x80128670 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80128688 } else { 0x80128678 };
            }
            0x80128678 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[5] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801286BC; return; }
                cur_pc = 0x80128680;
            }
            0x80128680 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801286F4; return;
            }
            0x80128688 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[17] == p.r[2];
                p.r[5] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801286D8; return; }
                cur_pc = 0x80128694;
            }
            0x80128694 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801286F4; return;
            }
            0x8012869C => {
                cyc += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.r[5] = p.r[16];
                p.r[31] = 0x801286AC;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x801286AC => {
                cyc += 2;
                p.r[31] = 0x801286B4;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801286b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801286B4 => {
                cyc += 2;
                cur_pc = 0x80128714;
            }
            0x801286BC => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.r[31] = 0x801286C8;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x801286C8 => {
                cyc += 2;
                p.r[31] = 0x801286D0;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38E4; return;
            }
            0x801286D0 => {
                cyc += 2;
                cur_pc = 0x80128714;
            }
            0x801286D8 => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.r[31] = 0x801286E4;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x801286E4 => {
                cyc += 2;
                p.r[31] = 0x801286EC;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D38CC; return;
            }
            0x801286EC => {
                cyc += 2;
                cur_pc = 0x80128714;
            }
            0x801286F4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128714;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128714 => {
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
            0x80128740 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x801287BC } else { 0x80128754 };
            }
            0x80128754 => {
                cyc += 3;
                p.r[2] = 0x00000009;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012878C } else { 0x80128760 };
            }
            0x80128760 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80128778 } else { 0x80128768 };
            }
            0x80128768 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x8012879C } else { 0x80128770 };
            }
            0x80128770 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128834; return;
            }
            0x80128778 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x801287AC } else { 0x80128784 };
            }
            0x80128784 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80128834; return;
            }
            0x8012878C => {
                cyc += 2;
                p.r[31] = 0x80128794;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38F0; return;
            }
            0x80128794 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000630);
                p.cycles = cyc; p.pc = 0x80128828; return;
            }
            0x8012879C => {
                cyc += 2;
                p.r[31] = 0x801287A4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38D8; return;
            }
            0x801287A4 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000608);
                p.cycles = cyc; p.pc = 0x80128828; return;
            }
            0x801287AC => {
                cyc += 2;
                p.r[31] = 0x801287B4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38C0; return;
            }
            0x801287B4 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x0000066C);
                p.cycles = cyc; p.pc = 0x80128828; return;
            }
            0x801287BC => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = 0x00000009;
                if b_taken { p.cycles = cyc; p.pc = 0x80128834; return; }
                cur_pc = 0x801287C8;
            }
            0x801287C8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x801287FC } else { 0x801287D0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801287d0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801287D0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801287E8 } else { 0x801287D8 };
            }
            0x801287D8 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x8012880C } else { 0x801287E0 };
            }
            0x801287E0 => {
                cyc += 2;
                cur_pc = 0x80128834;
            }
            0x801287E8 => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x8012881C } else { 0x801287F4 };
            }
            0x801287F4 => {
                cyc += 2;
                cur_pc = 0x80128834;
            }
            0x801287FC => {
                cyc += 2;
                p.r[31] = 0x80128804;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38FC; return;
            }
            0x80128804 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000644);
                cur_pc = 0x80128828;
            }
            0x8012880C => {
                cyc += 2;
                p.r[31] = 0x80128814;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38E4; return;
            }
            0x80128814 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x0000061C);
                cur_pc = 0x80128828;
            }
            0x8012881C => {
                cyc += 2;
                p.r[31] = 0x80128824;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D38CC; return;
            }
            0x80128824 => {
                cyc += 1;
                p.r[4] = p.r[16].wrapping_add(0x00000680);
                cur_pc = 0x80128828;
            }
            0x80128828 => {
                cyc += 3;
                p.r[5] = p.r[16];
                p.r[31] = 0x80128834;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8015E780; return;
            }
            0x80128834 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128848 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80128868;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D3908; return;
            }
            0x80128868 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000658);
                p.r[5] = p.r[16];
                p.r[31] = 0x80128878;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E780; return;
            }
            0x80128878 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128890 => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6];
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000040DC));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                let b_taken = p.r[3] == 0u32;
                p.r[21] = p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x80128980; return; }
                cur_pc = 0x801288EC;
            }
            0x801288EC => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80128980; return; }
                cur_pc = 0x801288F8;
            }
            0x801288F8 => {
                cyc += 2;
                p.r[31] = 0x80128900;
                p.cycles = cyc; p.pc = 0x8015F194; return;
            }
            0x80128900 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80128980; return; }
                cur_pc = 0x8012890C;
            }
            0x8012890C => {
                cyc += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8012892C } else { 0x80128914 };
            }
            0x80128914 => {
                cyc += 6;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[5] = 0x80160000;
                p.r[5] = 0x801640DC;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[6] = p.r[19];
                cur_pc = 0x80128940;
            }
            0x8012892C => {
                cyc += 5;
                p.r[5] = 0x80160000;
                p.r[5] = 0x801640DC;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                cur_pc = 0x80128940;
            }
            0x80128940 => {
                cyc += 2;
                p.r[31] = 0x80128948;
                p.cycles = cyc; p.pc = 0x8015F378; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128948(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80128948 => {
                cyc += 11;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[23]);
                p.r[4] = p.r[18] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[18]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(0x000000CC);
                p.r[4] = p.r[22].wrapping_add(p.r[4]);
                p.r[5] = p.r[16];
                p.r[31] = 0x80128974;
                p.r[6] = p.r[22];
                p.cycles = cyc; p.pc = 0x8015E57C; return;
            }
            0x80128974 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80128980;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D3744; return;
            }
            0x80128980 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801289B0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000040DC));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80128A08 } else { 0x801289E8 };
            }
            0x801289E8 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x000000CC);
                cur_pc = if b_taken { 0x80128A08 } else { 0x801289F0 };
            }
            0x801289F0 => {
                cyc += 3;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.r[31] = 0x801289FC;
                p.r[5] = p.r[7];
                p.cycles = cyc; p.pc = 0x8015E780; return;
            }
            0x801289FC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80128A08;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D3744; return;
            }
            0x80128A08 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128A1C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x000000CC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x80128A3C;
            }
            0x80128A3C => {
                cyc += 2;
                p.r[31] = 0x80128A44;
                p.r[4] = p.r[18].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A44 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x80128A3C } else { 0x80128A54 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80128A54 => {
                cyc += 2;
                p.r[31] = 0x80128A5C;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A5C => {
                cyc += 2;
                p.r[31] = 0x80128A64;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A64 => {
                cyc += 2;
                p.r[31] = 0x80128A6C;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A6C => {
                cyc += 2;
                p.r[31] = 0x80128A74;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A74 => {
                cyc += 2;
                p.r[31] = 0x80128A7C;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A7C => {
                cyc += 2;
                p.r[31] = 0x80128A84;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A84 => {
                cyc += 2;
                p.r[31] = 0x80128A8C;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.cycles = cyc; p.pc = 0x8015E82C; return;
            }
            0x80128A8C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128AA8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x000000CC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x80128AC8;
            }
            0x80128AC8 => {
                cyc += 2;
                p.r[31] = 0x80128AD0;
                p.r[4] = p.r[18].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x8015E17C; return;
            }
            0x80128AD0 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x80128AC8 } else { 0x80128AE0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80128AE0 => {
                cyc += 2;
                p.r[31] = 0x80128AE8;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.cycles = cyc; p.pc = 0x8015E17C; return;
            }
            0x80128AE8 => {
                cyc += 2;
                p.r[31] = 0x80128AF0;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.cycles = cyc; p.pc = 0x8015E17C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128af0(p: &mut Psx) {
    match p.pc {
            0x80128AF0 => {
                p.cycles += 2;
                p.r[31] = 0x80128AF8;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.pc = 0x8015E17C; return;
            }
            0x80128AF8 => {
                p.cycles += 2;
                p.r[31] = 0x80128B00;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.pc = 0x8015E17C; return;
            }
            0x80128B00 => {
                p.cycles += 2;
                p.r[31] = 0x80128B08;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.pc = 0x8015E17C; return;
            }
            0x80128B08 => {
                p.cycles += 2;
                p.r[31] = 0x80128B10;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.pc = 0x8015E17C; return;
            }
            0x80128B10 => {
                p.cycles += 2;
                p.r[31] = 0x80128B18;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.pc = 0x8015E17C; return;
            }
            0x80128B18 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80128B34 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80128B44;
                p.r[4] = 0x00000000;
                p.pc = 0x8014102C; return;
            }
            0x80128B44 => {
                p.cycles += 2;
                p.r[31] = 0x80128B4C;
                p.r[4] = 0x00000000;
                p.pc = 0x8014129C; return;
            }
            0x80128B4C => {
                p.cycles += 2;
                p.r[31] = 0x80128B54;
                p.pc = 0x8013FBC4; return;
            }
            0x80128B54 => {
                p.cycles += 2;
                p.r[31] = 0x80128B5C;
                p.pc = 0x8015510C; return;
            }
            0x80128B5C => {
                p.cycles += 2;
                p.r[31] = 0x80128B64;
                p.pc = 0x80150B40; return;
            }
            0x80128B64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80128B74 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128B88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80145DE8; return;
            }
            0x80128B88 => {
                p.cycles += 2;
                p.r[31] = 0x80128B90;
                p.r[4] = 0x00000000;
                p.pc = 0x80141430; return;
            }
            0x80128B90 => {
                p.cycles += 2;
                p.r[31] = 0x80128B98;
                p.pc = 0x801452F0; return;
            }
            0x80128B98 => {
                p.cycles += 2;
                p.r[31] = 0x80128BA0;
                p.pc = 0x80128B34; return;
            }
            0x80128BA0 => {
                p.cycles += 2;
                p.r[31] = 0x80128BA8;
                p.pc = 0x800D1A64; return;
            }
            0x80128BA8 => {
                p.cycles += 2;
                p.r[31] = 0x80128BB0;
                p.r[16] = p.r[2];
                p.pc = 0x800D1A74; return;
            }
            0x80128BB0 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80128BBC;
                p.r[5] = p.r[2];
                p.pc = 0x8014DAA4; return;
            }
            0x80128BBC => {
                p.cycles += 2;
                p.r[31] = 0x80128BC4;
                p.pc = 0x8016069C; return;
            }
            0x80128BC4 => {
                p.cycles += 2;
                p.r[31] = 0x80128BCC;
                p.pc = 0x8015F0EC; return;
            }
            0x80128BCC => {
                p.cycles += 2;
                p.r[31] = 0x80128BD4;
                p.pc = 0x80156D08; return;
            }
            0x80128BD4 => {
                p.cycles += 2;
                p.r[31] = 0x80128BDC;
                p.pc = 0x8015DB68; return;
            }
            0x80128BDC => {
                p.cycles += 2;
                p.r[31] = 0x80128BE4;
                p.pc = 0x8015E8EC; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80128be4(p: &mut Psx) {
    match p.pc {
            0x80128BE4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80128BF0;
                p.pc = 0x801281EC; return;
            }
            0x80128BF0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128C18;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt; return;
            }
            0x80128C18 => {
                p.cycles += 2;
                p.r[31] = 0x80128C20;
                p.pc = 0x80113F30; return;
            }
            0x80128C20 => {
                p.cycles += 2;
                p.r[31] = 0x80128C28;
                p.pc = 0x80121B30; return;
            }
            0x80128C28 => {
                p.cycles += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000140;
                p.r[31] = 0x80128C3C;
                p.r[7] = 0x000000F0;
                p.pc = 0x80121BE4; return;
            }
            0x80128C3C => {
                p.cycles += 5;
                p.r[4] = 0x00000140;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000140;
                p.r[31] = 0x80128C50;
                p.r[7] = 0x000000F0;
                p.pc = 0x80121BE4; return;
            }
            0x80128C50 => {
                p.cycles += 2;
                p.r[31] = 0x80128C58;
                p.pc = 0x80121BAC; return;
            }
            0x80128C58 => {
                p.cycles += 2;
                p.r[31] = 0x80128C60;
                p.r[4] = 0x00000001;
                p.pc = 0x80141430; return;
            }
            0x80128C60 => {
                p.cycles += 2;
                p.r[31] = 0x80128C68;
                p.pc = 0x800D1A84; return;
            }
            0x80128C68 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80128C7C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF638;
                p.r[31] = 0x80128C94;
                p.r[4] = 0x80010000;
                p.pc = 0x8014DA30; return;
            }
            0x80128C94 => {
                p.cycles += 2;
                p.r[31] = 0x80128C9C;
                p.r[4] = 0x80010000;
                p.pc = 0x801283F8; return;
            }
            0x80128C9C => {
                p.cycles += 2;
                p.r[31] = 0x80128CA4;
                p.pc = 0x801539DC; return;
            }
            0x80128CA4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CAC;
                p.pc = 0x801495C0; return;
            }
            0x80128CAC => {
                p.cycles += 2;
                p.r[31] = 0x80128CB4;
                p.r[4] = 0x00000000;
                p.pc = 0x800D1B94; return;
            }
            0x80128CB4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CBC;
                p.pc = 0x8015580C; return;
            }
            0x80128CBC => {
                p.cycles += 2;
                p.r[31] = 0x80128CC4;
                p.pc = 0x8015155C; return;
            }
            0x80128CC4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CCC;
                p.pc = 0x80119698; return;
            }
            0x80128CCC => {
                p.cycles += 2;
                p.r[31] = 0x80128CD4;
                p.pc = 0x801215EC; return;
            }
            0x80128CD4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80128CE4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128CF8;
                p.r[16] = p.r[4];
                p.pc = 0x80119848; return;
            }
            0x80128CF8 => {
                p.cycles += 2;
                p.r[31] = 0x80128D00;
                p.pc = 0x80114380; return;
            }
            0x80128D00 => {
                p.cycles += 2;
                p.r[31] = 0x80128D08;
                p.pc = 0x80124A00; return;
            }
            0x80128D08 => {
                p.cycles += 2;
                p.r[31] = 0x80128D10;
                p.pc = 0x801495C0; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80128d10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80128D10 => {
                cyc += 2;
                p.r[31] = 0x80128D18;
                p.cycles = cyc; p.pc = 0x8014B328; return;
            }
            0x80128D18 => {
                cyc += 2;
                p.r[31] = 0x80128D20;
                p.cycles = cyc; p.pc = 0x801515C8; return;
            }
            0x80128D20 => {
                cyc += 2;
                p.r[31] = 0x80128D28;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D1B94; return;
            }
            0x80128D28 => {
                cyc += 2;
                p.r[31] = 0x80128D30;
                p.cycles = cyc; p.pc = 0x8015580C; return;
            }
            0x80128D30 => {
                cyc += 2;
                p.r[31] = 0x80128D38;
                p.cycles = cyc; p.pc = 0x80148660; return;
            }
            0x80128D38 => {
                cyc += 2;
                p.r[31] = 0x80128D40;
                p.cycles = cyc; p.pc = 0x8010AE04; return;
            }
            0x80128D40 => {
                cyc += 2;
                p.r[31] = 0x80128D48;
                p.cycles = cyc; p.pc = 0x80124EF8; return;
            }
            0x80128D48 => {
                cyc += 2;
                p.r[31] = 0x80128D50;
                p.cycles = cyc; p.pc = 0x80125844; return;
            }
            0x80128D50 => {
                cyc += 2;
                p.r[31] = 0x80128D58;
                p.cycles = cyc; p.pc = 0x801539DC; return;
            }
            0x80128D58 => {
                cyc += 2;
                p.r[31] = 0x80128D60;
                p.cycles = cyc; p.pc = 0x800D3198; return;
            }
            0x80128D60 => {
                cyc += 2;
                p.r[31] = 0x80128D68;
                p.cycles = cyc; p.pc = 0x80114E08; return;
            }
            0x80128D68 => {
                cyc += 2;
                p.r[31] = 0x80128D70;
                p.cycles = cyc; p.pc = 0x80108F70; return;
            }
            0x80128D70 => {
                cyc += 2;
                p.r[31] = 0x80128D78;
                p.cycles = cyc; p.pc = 0x800D42E0; return;
            }
            0x80128D78 => {
                cyc += 2;
                p.r[31] = 0x80128D80;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D1C70; return;
            }
            0x80128D80 => {
                cyc += 2;
                p.r[31] = 0x80128D88;
                p.cycles = cyc; p.pc = 0x800D7A28; return;
            }
            0x80128D88 => {
                cyc += 2;
                p.r[31] = 0x80128D90;
                p.cycles = cyc; p.pc = 0x80112820; return;
            }
            0x80128D90 => {
                cyc += 2;
                p.r[31] = 0x80128D98;
                p.cycles = cyc; p.pc = 0x800D90C0; return;
            }
            0x80128D98 => {
                cyc += 2;
                p.r[31] = 0x80128DA0;
                p.cycles = cyc; p.pc = 0x800D87F0; return;
            }
            0x80128DA0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128DB4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128DC8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8011A024; return;
            }
            0x80128DC8 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80128DD8;
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80128DD8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80128DFC } else { 0x80128DE0 };
            }
            0x80128DE0 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x80128EB0; return;
            }
            0x80128DFC => {
                cyc += 2;
                p.r[31] = 0x80128E04;
                p.cycles = cyc; p.pc = 0x800D3844; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128e04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80128E04 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x80128E2C } else { 0x80128E10 };
            }
            0x80128E10 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x0000000B;
                cur_pc = 0x80128EB0;
            }
            0x80128E2C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000000B;
                cur_pc = if b_taken { 0x80128E50 } else { 0x80128E34 };
            }
            0x80128E34 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x00000008;
                cur_pc = 0x80128EB0;
            }
            0x80128E50 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x80128E74 } else { 0x80128E58 };
            }
            0x80128E58 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x00000002;
                cur_pc = 0x80128EB0;
            }
            0x80128E74 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x80128E98 } else { 0x80128E7C };
            }
            0x80128E7C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x00000006;
                cur_pc = 0x80128EB0;
            }
            0x80128E98 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x80128EB0;
            }
            0x80128EB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128EC4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128EC4 => {
                cyc += 2;
                p.r[31] = 0x80128ECC;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80128ECC => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[3];
                cur_pc = if b_taken { 0x80128EE8 } else { 0x80128EE4 };
            }
            0x80128EE4 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80128EE8;
            }
            0x80128EE8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[5] = p.r[2];
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80128F0C } else { 0x80128F08 };
            }
            0x80128F08 => {
                cyc += 1;
                p.r[5] = p.r[6];
                cur_pc = 0x80128F0C;
            }
            0x80128F0C => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80128F28;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x80128F28 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128F3C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80128F4C;
                p.cycles = cyc; p.pc = 0x800D3860; return;
            }
            0x80128F4C => {
                cyc += 2;
                p.r[31] = 0x80128F54;
                p.cycles = cyc; p.pc = 0x8011A248; return;
            }
            0x80128F54 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128F64 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000002;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128F94;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80128F94 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6038A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60389];
                                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[6] = p.r[4];
                cur_pc = if b_taken { 0x80128FC4 } else { 0x80128FC0 };
            }
            0x80128FC0 => {
                cyc += 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x80128FC4;
            }
            0x80128FC4 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[6]);
                p.r[31] = 0x80128FE0;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128fe0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80128FE0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80128FEC;
                p.cycles = cyc; p.pc = 0x801605B4; return;
            }
            0x80128FEC => {
                cyc += 2;
                p.r[31] = 0x80128FF4;
                p.cycles = cyc; p.pc = 0x800D3860; return;
            }
            0x80128FF4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80129000;
                p.cycles = cyc; p.pc = 0x8016016C; return;
            }
            0x80129000 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129010 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = p.r[4];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[31] = 0x80129030;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80129030 => {
                cyc += 8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80180BD0;
                p.r[5] = 0x80180BD0;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180BD8;
                p.r[31] = 0x80129050;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x80129050 => {
                cyc += 7;
                p.r[17] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[17];
                p.r[5] = p.r[16];
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180BDC;
                p.r[31] = 0x8012906C;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012906C => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012907C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012907C => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012908C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121A2C; return;
            }
            0x8012908C => {
                cyc += 5;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801290A0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801290A0 => {
                cyc += 2;
                p.r[31] = 0x801290A8;
                p.cycles = cyc; p.pc = 0x800D3198; return;
            }
            0x801290A8 => {
                cyc += 2;
                p.r[31] = 0x801290B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D1C70; return;
            }
            0x801290B0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801290CC => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80129104;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80129104 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80129124 } else { 0x80129110 };
            }
            0x80129110 => {
                cyc += 2;
                p.r[31] = 0x80129118;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80129118 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = 0x00000002;
                cur_pc = if b_taken { 0x80129128 } else { 0x80129124 };
            }
            0x80129124 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x80129128;
            }
            0x80129128 => {
                cyc += 2;
                p.r[31] = 0x80129130;
                p.cycles = cyc; p.pc = 0x80150C7C; return;
            }
            0x80129130 => {
                cyc += 2;
                p.r[2] = p.r[16] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x80129138;
            }
            0x80129138 => {
                cyc += 2;
                p.r[31] = 0x80129140;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x80129140 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) < 0;
                cur_pc = if b_taken { 0x80129150 } else { 0x80129148 };
            }
            0x80129148 => {
                cyc += 2;
                p.r[31] = 0x80129150;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80129150 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                if !b_taken { p.cycles = cyc; p.pc = 0x80129160; return; }
                cur_pc = 0x80129138;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129160(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129160 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x8012916C;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012916C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x8012918C } else { 0x80129178 };
            }
            0x80129178 => {
                cyc += 2;
                p.r[31] = 0x80129180;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80129180 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80129190 } else { 0x8012918C };
            }
            0x8012918C => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x80129190;
            }
            0x80129190 => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801291A8 } else { 0x80129198 };
            }
            0x80129198 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = if (p.r[19] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80129138; return; }
                cur_pc = 0x801291A0;
            }
            0x801291A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80129138; return; }
                cur_pc = 0x801291A8;
            }
            0x801291A8 => {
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
            0x801291CC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80129200;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80129200 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80129220 } else { 0x8012920C };
            }
            0x8012920C => {
                cyc += 2;
                p.r[31] = 0x80129214;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80129214 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = 0x00000002;
                cur_pc = if b_taken { 0x80129224 } else { 0x80129220 };
            }
            0x80129220 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x80129224;
            }
            0x80129224 => {
                cyc += 2;
                p.r[31] = 0x8012922C;
                p.r[17] = p.r[17] << 16;
                p.cycles = cyc; p.pc = 0x80150C7C; return;
            }
            0x8012922C => {
                cyc += 2;
                p.r[31] = 0x80129234;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x80129234 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) < 0;
                cur_pc = if b_taken { 0x80129244 } else { 0x8012923C };
            }
            0x8012923C => {
                cyc += 2;
                p.r[31] = 0x80129244;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80129244 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012922C } else { 0x80129254 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80129254 => {
                cyc += 2;
                p.r[31] = 0x8012925C;
                p.r[4] = ((p.r[17] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x8012925C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80129280; return; }
                cur_pc = 0x80129268;
            }
            0x80129268 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) < 0;
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012922C } else { 0x80129270 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80129270 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012922C } else { 0x80129278 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80129278 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129284; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129280 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x80129284;
            }
            0x80129284 => {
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
            0x801292A4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x801292C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012CB90; return;
            }
            0x801292C8 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[31] = 0x801292D8;
                p.r[18] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012CBD4; return;
            }
            0x801292D8 => {
                cyc += 5;
                p.r[16] = p.r[2] << 24;
                p.r[16] = ((p.r[16] as i32) >> 24) as u32;
                p.r[4] = p.r[17];
                p.r[31] = 0x801292EC;
                p.r[16] = p.r[16] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012CB84; return;
            }
            0x801292EC => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = p.r[16];
                p.r[6] = p.r[2] & 0xFF;
                p.r[31] = 0x80129300;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012CE04; return;
            }
            0x80129300 => {
                cyc += 4;
                p.r[4] = p.r[2] & 0xFFFF;
                p.r[5] = 0x0000000A;
                p.r[31] = 0x80129310;
                p.r[6] = 0x00000005;
                p.cycles = cyc; p.pc = 0x8012CF94; return;
            }
            0x80129310 => {
                cyc += 7;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80191074;
                p.r[4] = 0x80191074;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180BE0;
                p.r[31] = 0x8012932C;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012932C => {
                cyc += 9;
                p.r[4] = 0x00000000;
                p.r[11] = 0x800D0000;
                p.r[11] = 0x800CFB20;
                p.r[10] = 0x0000005F;
                p.r[9] = 0x0000003C;
                p.r[8] = 0x00000040;
                p.r[7] = 0x0000003E;
                p.r[6] = 0x0000003D;
                p.r[5] = p.r[16].wrapping_add(0x00000007);
                cur_pc = 0x80129350;
            }
            0x80129350 => {
                cyc += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001074)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x801293E0 } else { 0x80129370 };
            }
            0x80129370 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r32(p.r[2]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129384 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[10] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801293E4;
            }
            0x80129398 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[9] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801293E4;
            }
            0x801293AC => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[8] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801293E4;
            }
            0x801293C0 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[7] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801293E4;
            }
            0x801293D4 => {
                cyc += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[6] as u8);
                cur_pc = 0x801293E0;
            }
            0x801293E0 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801293E4;
            }
            0x801293E4 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80129350 } else { 0x801293F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801293F0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012940C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.r[31] = 0x80129420;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80129420 => {
                cyc += 2;
                p.r[31] = 0x80129428;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80129428 => {
                cyc += 2;
                p.r[31] = 0x80129430;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80129430 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012943C;
                p.cycles = cyc; p.pc = 0x801605B4; return;
            }
            0x8012943C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80129448;
                p.cycles = cyc; p.pc = 0x8016016C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129448(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129448 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x80129454;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80129454 => {
                cyc += 8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000005;
                p.w8(p.r[29].wrapping_add(0x0000001B), p.r[2] as u8);
                p.r[2] = 0x00000028;
                p.w8(p.r[29].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[31] = 0x80129474;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x80129474 => {
                cyc += 21;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[3] = 0x00000140;
                p.r[2] = 0x000000F0;
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = 0x000000F0;
                p.w16(p.r[29].wrapping_add(0x00000020), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[3] as u16);
                p.w8(p.r[29].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000001E), 0u32 as u8);
                p.r[31] = 0x801294C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x801294C8 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801294DC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144978; return;
            }
            0x801294DC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801294E8;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x801294E8 => {
                cyc += 2;
                p.r[31] = 0x801294F0;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x801419D0; return;
            }
            0x801294F0 => {
                cyc += 2;
                p.r[31] = 0x801294F8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x801294F8 => {
                cyc += 2;
                p.r[31] = 0x80129500;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80129500 => {
                cyc += 2;
                p.r[31] = 0x80129508;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80129508 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80129514;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80129514 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129528 => {
                cyc += 28;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF66C;
                p.r[2] = p.ram[0x33D9B];
                p.r[3] = p.ram[0x33D9C];
                p.r[4] = p.ram[0x33D9D];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[4]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[2] = 0x00000001;
                p.r[21] = 0x800D0000;
                p.r[21] = 0x800CF64C;
                p.r[22] = 0x800D0000;
                p.r[22] = 0x800CF65C;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.r[31] = 0x80129598;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x80129598 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x80129ACC; return; }
                cur_pc = 0x801295A0;
            }
            0x801295A0 => {
                cyc += 2;
                p.r[31] = 0x801295A8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801295A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x801295DC } else { 0x801295B4 };
            }
            0x801295B4 => {
                cyc += 2;
                p.r[31] = 0x801295BC;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801295BC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x801295D4 } else { 0x801295C4 };
            }
            0x801295C4 => {
                cyc += 2;
                p.r[31] = 0x801295CC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801295CC => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = if 0u32 < p.r[2] { 1 } else { 0 };
                cur_pc = 0x801295D4;
            }
            0x801295D4 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[20] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80129ACC; return; }
                cur_pc = 0x801295DC;
            }
            0x801295DC => {
                cyc += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000002;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129608;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129608 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6038A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60389];
                                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x80129638 } else { 0x80129634 };
            }
            0x80129634 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80129638;
            }
            0x80129638 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80129654;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129654(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129654 => {
                cyc += 2;
                p.r[31] = 0x8012965C;
                p.cycles = cyc; p.pc = 0x8012940C; return;
            }
            0x8012965C => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = 0x0000009F;
                p.r[6] = 0x0000003C;
                p.r[31] = 0x80129670;
                p.r[7] = p.r[21];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129670 => {
                cyc += 3;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80129680 } else { 0x8012967C };
            }
            0x8012967C => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                cur_pc = 0x80129680;
            }
            0x80129680 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[4]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0x0000009F;
                p.r[31] = 0x80129694;
                p.r[6] = 0x0000008C;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129694 => {
                cyc += 3;
                p.r[19] = 0x00000001;
                let b_taken = p.r[17] != p.r[19];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801296A4 } else { 0x801296A0 };
            }
            0x801296A0 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                cur_pc = 0x801296A4;
            }
            0x801296A4 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[4]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0x0000009F;
                p.r[6] = 0x000000A0;
                p.r[31] = 0x801296BC;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x801296BC => {
                cyc += 4;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[31] = 0x801296CC;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8012CC04; return;
            }
            0x801296CC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x8012971C } else { 0x801296D4 };
            }
            0x801296D4 => {
                cyc += 2;
                p.r[31] = 0x801296DC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8012CB90; return;
            }
            0x801296DC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8012971C } else { 0x801296E8 };
            }
            0x801296E8 => {
                cyc += 2;
                p.r[31] = 0x801296F0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012CBD4; return;
            }
            0x801296F0 => {
                cyc += 5;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = 0x0000000C;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8012971C } else { 0x80129704 };
            }
            0x80129704 => {
                cyc += 2;
                p.r[31] = 0x8012970C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012CBD4; return;
            }
            0x8012970C => {
                cyc += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2] ^ 0xD;
                p.r[18] = if 0u32 < p.r[2] { 1 } else { 0 };
                cur_pc = 0x8012971C;
            }
            0x8012971C => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[16] = p.r[20] << 16;
                cur_pc = if b_taken { 0x80129760 } else { 0x80129724 };
            }
            0x80129724 => {
                cyc += 2;
                p.r[31] = 0x8012972C;
                p.cycles = cyc; p.pc = 0x801292A4; return;
            }
            0x8012972C => {
                cyc += 5;
                p.r[4] = 0x00000005;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000A1;
                p.r[31] = 0x80129740;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x80129740 => {
                cyc += 6;
                p.r[4] = 0x00000005;
                p.r[5] = 0x0000009F;
                p.r[7] = 0x80190000;
                p.r[7] = 0x80191074;
                p.r[31] = 0x80129758;
                p.r[6] = 0x000000DE;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129758 => {
                cyc += 2;
                p.r[31] = 0x80129760;
                p.r[4] = 0x00000005;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x80129760 => {
                cyc += 2;
                p.r[31] = 0x80129768;
                p.r[4] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x80129768 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80129784; return; }
                cur_pc = 0x80129774;
            }
            0x80129774 => {
                cyc += 2;
                p.r[31] = 0x8012977C;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012977c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012977C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129760; return;
            }
            0x80129784 => {
                cyc += 2;
                p.r[31] = 0x8012978C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150C50; return;
            }
            0x8012978C => {
                cyc += 2;
                p.r[18] = p.r[20] << 16;
                p.r[19] = ((p.r[18] as i32) >> 16) as u32;
                cur_pc = 0x80129794;
            }
            0x80129794 => {
                cyc += 2;
                p.r[31] = 0x8012979C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8012979C => {
                cyc += 2;
                p.r[31] = 0x801297A4;
                p.r[16] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x801297A4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x801297B0;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801297B0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x801297CC } else { 0x801297BC };
            }
            0x801297BC => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x801297EC } else { 0x801297C4 };
            }
            0x801297C4 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                cur_pc = 0x801297EC;
            }
            0x801297CC => {
                cyc += 2;
                p.r[31] = 0x801297D4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x801297D4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8012986C } else { 0x801297E0 };
            }
            0x801297E0 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x801297EC } else { 0x801297E8 };
            }
            0x801297E8 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x801297EC;
            }
            0x801297EC => {
                cyc += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0x0000001C;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129830;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129830 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012983C;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012983C => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129864;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129864 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129A58; return;
            }
            0x8012986C => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[31] = 0x80129878;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x80129878 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x0000001D;
                if b_taken { p.cycles = cyc; p.pc = 0x80129A58; return; }
                cur_pc = 0x80129884;
            }
            0x80129884 => {
                cyc += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801298C8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801298C8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x801298D4;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x801298D4 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801298FC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801298FC => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80129914; return; }
                cur_pc = 0x80129904;
            }
            0x80129904 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x801299EC } else { 0x8012990C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012990c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012990C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129A58; return;
            }
            0x80129914 => {
                cyc += 2;
                p.r[31] = 0x8012991C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8012991C => {
                cyc += 11;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000020)) as u32;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129948;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129948 => {
                cyc += 2;
                p.r[31] = 0x80129950;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80129950 => {
                cyc += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x8012996C } else { 0x80129968 };
            }
            0x80129968 => {
                cyc += 1;
                p.r[4] = p.r[5];
                cur_pc = 0x8012996C;
            }
            0x8012996C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[4]);
                p.r[5] = p.r[2];
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80129990 } else { 0x8012998C };
            }
            0x8012998C => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80129990;
            }
            0x80129990 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x801299AC;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x801299AC => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x801299B8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x801299B8 => {
                cyc += 2;
                p.r[31] = 0x801299C0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x801299C0 => {
                cyc += 2;
                p.r[31] = 0x801299C8;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80150C50; return;
            }
            0x801299C8 => {
                cyc += 2;
                p.r[31] = 0x801299D0;
                p.r[4] = ((p.r[18] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x801299D0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80129ACC; return; }
                cur_pc = 0x801299DC;
            }
            0x801299DC => {
                cyc += 2;
                p.r[31] = 0x801299E4;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x801299E4 => {
                cyc += 2;
                cur_pc = 0x801299C8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801299EC => {
                cyc += 2;
                p.r[31] = 0x801299F4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x801299F4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80129A00;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80129A00 => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = 0x0000009F;
                p.r[6] = 0x00000073;
                p.r[31] = 0x80129A14;
                p.r[7] = p.r[22];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129A14 => {
                cyc += 3;
                p.r[4] = 0x0000003C;
                p.r[31] = 0x80129A20;
                p.r[5] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x80129A20 => {
                cyc += 3;
                p.r[4] = 0x00000002;
                p.r[31] = 0x80129A2C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            0x80129A2C => {
                cyc += 2;
                p.r[31] = 0x80129A34;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80129A34 => {
                cyc += 2;
                p.r[31] = 0x80129A3C;
                p.r[4] = ((p.r[18] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x80129A3C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80129ACC } else { 0x80129A48 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129a48(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129A48 => {
                cyc += 2;
                p.r[31] = 0x80129A50;
                p.cycles = cyc; p.pc = 0x80150C7C; return;
            }
            0x80129A50 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129A34; return;
            }
            0x80129A58 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80129794; return; }
                cur_pc = 0x80129A60;
            }
            0x80129A60 => {
                cyc += 2;
                p.r[31] = 0x80129A68;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80129A68 => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = 0x0000009F;
                p.r[6] = 0x0000003C;
                p.r[31] = 0x80129A7C;
                p.r[7] = p.r[21];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129A7C => {
                cyc += 3;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80129A8C } else { 0x80129A88 };
            }
            0x80129A88 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                cur_pc = 0x80129A8C;
            }
            0x80129A8C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[4]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0x0000009F;
                p.r[31] = 0x80129AA0;
                p.r[6] = 0x0000008C;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129AA0 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80129AB0 } else { 0x80129AAC };
            }
            0x80129AAC => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                cur_pc = 0x80129AB0;
            }
            0x80129AB0 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[4]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0x0000009F;
                p.r[31] = 0x80129AC4;
                p.r[6] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80129AC4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80129794; return;
            }
            0x80129ACC => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129AF8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80129B10;
                p.cycles = cyc; p.pc = 0x8012CB90; return;
            }
            0x80129B10 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129B20 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80129B3C;
                p.cycles = cyc; p.pc = 0x8012CB9C; return;
            }
            0x80129B3C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129B4C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80129B64;
                p.cycles = cyc; p.pc = 0x8012A998; return;
            }
            0x80129B64 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129B74 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80129B8C;
                p.cycles = cyc; p.pc = 0x8012AA5C; return;
            }
            0x80129B8C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129B9C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80129BB8;
                p.cycles = cyc; p.pc = 0x8012ABD0; return;
            }
            0x80129BB8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129BC8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80129BEC;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129bec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129BEC => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80129C54 } else { 0x80129BFC };
            }
            0x80129BFC => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB38));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129C14 => {
                cyc += 4;
                p.r[2] = 0x00000026;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00000013;
                cur_pc = 0x80129C60;
            }
            0x80129C24 => {
                cyc += 4;
                p.r[2] = 0x0000002E;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00000017;
                cur_pc = 0x80129C60;
            }
            0x80129C34 => {
                cyc += 4;
                p.r[2] = 0x00000032;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00000019;
                cur_pc = 0x80129C60;
            }
            0x80129C44 => {
                cyc += 4;
                p.r[2] = 0x0000003C;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x0000001E;
                cur_pc = 0x80129C60;
            }
            0x80129C54 => {
                cyc += 3;
                p.r[2] = 0x00000050;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00000028;
                cur_pc = 0x80129C60;
            }
            0x80129C60 => {
                cyc += 7;
                p.w16(p.r[17], p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80129C7C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80160000;
                p.r[18] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80129CB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x80129CB4 => {
                cyc += 14;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[16] = 0x80160000;
                p.r[16] = 0x80164618;
                p.r[17] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[4] = p.r[18];
                p.w16(p.r[19], p.r[2] as u16);
                p.r[31] = 0x80129CEC;
                p.r[16] = 0x8016462A;
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x80129CEC => {
                cyc += 18;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.w16(p.r[20], p.r[2] as u16);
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
            0x80129D34 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = 0x00000009;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80129D6C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012CB90; return;
            }
            0x80129D6C => {
                cyc += 10;
                p.r[17] = 0x80160000;
                p.r[17] = 0x80164840;
                p.r[4] = 0x80164840;
                p.r[5] = 0x00000140;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[16] = 0x000000F0;
                p.w32(p.r[28].wrapping_add(0x000006C8), p.r[2]);
                p.r[31] = 0x80129D94;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x80129D94 => {
                cyc += 8;
                p.r[18] = 0x80160000;
                p.r[18] = 0x80164788;
                p.r[4] = 0x80164788;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x80129DB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x80129DB4 => {
                cyc += 11;
                p.r[4] = p.r[17].wrapping_add(0x00000014);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[17] = 0x00000001;
                p.r[1] = 0x80160000;
                p.w8_ram(0x591E8, 0, p.r[17] as u8);
                p.r[1] = 0x80160000;
                p.w8_ram(0x591E7, 16, 0u32 as u8);
                p.r[31] = 0x80129DE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x80129DE0 => {
                cyc += 6;
                p.r[4] = p.r[18].wrapping_add(0x0000005C);
                p.r[5] = 0x00000140;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x80129DF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x80129DF8 => {
                cyc += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[1] = 0x80160000;
                p.w8_ram(0x591FF, 0, p.r[17] as u8);
                p.r[1] = 0x80160000;
                p.w8_ram(0x591FE, 16, 0u32 as u8);
                p.r[31] = 0x80129E14;
                p.r[5] = p.r[29].wrapping_add(0x0000001A);
                p.cycles = cyc; p.pc = 0x80129BC8; return;
            }
            0x80129E14 => {
                cyc += 4;
                p.r[18] = 0x00000000;
                p.r[22] = 0x80190000;
                p.r[22] = 0x8019108C;
                p.r[20] = 0x0000007F;
                cur_pc = 0x80129E24;
            }
            0x80129E24 => {
                cyc += 5;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[2] = p.r[18] << 16;
                p.r[31] = 0x80129E38;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x80129E38 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80129FA0; return; }
                cur_pc = 0x80129E44;
            }
            0x80129E44 => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[17] = p.r[2] << 3;
                p.r[16] = p.r[17].wrapping_add(p.r[22]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000009;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000002C;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x80129E70;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x80129E70 => {
                cyc += 34;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00001094), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A4), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010AC), p.r[2] as u16);
                p.r[2] = p.r[18] & 0x3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00001096), p.r[4] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109E), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A6), p.r[4] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010AE), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = if b_taken { 0x80129F04 } else { 0x80129EF8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129ef8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80129EF8 => {
                cyc += 3;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = 0x00000000;
                p.r[4] = 0x00000000;
                cur_pc = 0x80129F04;
            }
            0x80129F04 => {
                cyc += 39;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00001099), p.r[19] as u8);
                p.r[19] = p.r[19].wrapping_add(0x00000040);
                p.r[3] = p.r[18].wrapping_add(0x00000080);
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A1), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010B1), p.r[2] as u8);
                p.r[2] = p.r[21].wrapping_add(0x00000080);
                p.r[3] = p.r[3] & 0x3FF;
                p.r[3] = p.r[3] << 6;
                p.r[3] = p.r[3] | 0x30;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00001098), p.r[20] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A0), p.r[20] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A8), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010B0), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A9), p.r[4] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A2), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109A), p.r[3] as u16);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80129E24; return;
            }
            0x80129FA0 => {
                cyc += 11;
                p.r[4] = 0x80190000;
                p.r[4] = 0x801911F4;
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000009;
                p.r[1] = 0x80190000;
                p.w8_ram(0x6447D, 24, p.r[2] as u8);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x80190000;
                p.w8_ram(0x6447E, 24, p.r[2] as u8);
                p.r[31] = 0x80129FCC;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x80129FCC => {
                cyc += 18;
                p.r[2] = 0x0000007F;
                p.r[1] = 0x80190000;
                p.w8_ram(0x6447E, 0, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x6447E, 8, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x6447E, 16, p.r[2] as u8);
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
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

