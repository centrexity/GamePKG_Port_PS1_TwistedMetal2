// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801193E8 {
        if v_pc >= 0x80118018 && v_pc <= 0x801182CC { f_80118018(p); return; }
        if v_pc >= 0x801182E8 && v_pc <= 0x801185EC { f_801182e8(p); return; }
        if v_pc >= 0x801185F4 && v_pc <= 0x801188C8 { f_801185f4(p); return; }
        if v_pc >= 0x801188CC && v_pc <= 0x80118B8C { f_801188cc(p); return; }
        if v_pc >= 0x80118B9C && v_pc <= 0x80118E90 { f_80118b9c(p); return; }
        if v_pc >= 0x80118EB4 && v_pc <= 0x801190E8 { f_80118eb4(p); return; }
        if v_pc >= 0x801190F8 && v_pc <= 0x80119270 { f_801190f8(p); return; }
        if v_pc >= 0x80119278 && v_pc <= 0x801193DC { f_80119278(p); return; }
    } else {
        if v_pc < 0x80119AE0 {
            if v_pc >= 0x801193E8 && v_pc <= 0x801195E4 { f_801193e8(p); return; }
            if v_pc >= 0x801195F0 && v_pc <= 0x80119848 { f_801195f0(p); return; }
            if v_pc >= 0x8011986C && v_pc <= 0x801199B8 { f_8011986c(p); return; }
            if v_pc >= 0x801199CC && v_pc <= 0x80119ACC { f_801199cc(p); return; }
        } else {
            if v_pc >= 0x80119AE0 && v_pc <= 0x80119C08 { f_80119ae0(p); return; }
            if v_pc >= 0x80119C10 && v_pc <= 0x80119D3C { f_80119c10(p); return; }
            if v_pc >= 0x80119D4C && v_pc <= 0x80119E94 { f_80119d4c(p); return; }
            if v_pc >= 0x80119E9C && v_pc <= 0x80119FCC { f_80119e9c(p); return; }
            if v_pc >= 0x80119FDC && v_pc <= 0x80119FFC { f_80119fdc(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80118018(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80118018 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x8011803C;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8011803C => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x80118060 } else { 0x80118058 };
            }
            0x80118058 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x80118060;
            }
            0x80118060 => {
                cyc += 2;
                p.r[31] = 0x80118068;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x80118068 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80118088 } else { 0x80118084 };
            }
            0x80118084 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80118088;
            }
            0x80118088 => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x801180E0;
            }
            0x801180E0 => {
                cyc += 3;
                p.w32(p.r[6], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x801180EC => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0x00002D40;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0x00000800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80118128;
            }
            0x80118128 => {
                cyc += 3;
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x80118134 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18];
                p.r[31] = 0x80118160;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80118160 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118184;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80118184 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x801181A8 } else { 0x801181A0 };
            }
            0x801181A0 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x801181A8;
            }
            0x801181A8 => {
                cyc += 2;
                p.r[31] = 0x801181B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801181B0 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x801181D0 } else { 0x801181CC };
            }
            0x801181CC => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x801181D0;
            }
            0x801181D0 => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80118228;
            }
            0x80118228 => {
                cyc += 3;
                p.w32(p.r[6], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x80118234 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFE440;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFFC00;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80118270;
            }
            0x80118270 => {
                cyc += 3;
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x8011827C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18];
                p.r[31] = 0x801182A8;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801182A8 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x801182CC;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x801182CC => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801182F0 } else { 0x801182E8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801182e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801182E8 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x801182F0;
            }
            0x801182F0 => {
                cyc += 2;
                p.r[31] = 0x801182F8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801182F8 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80118318 } else { 0x80118314 };
            }
            0x80118314 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80118318;
            }
            0x80118318 => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -3999 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80118374 } else { 0x80118370 };
            }
            0x80118370 => {
                cyc += 1;
                p.w32(p.r[6], 0u32);
                cur_pc = 0x80118374;
            }
            0x80118374 => {
                cyc += 2;
                p.r[31] = 0x8011837C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80118BBC; return;
            }
            0x8011837C => {
                cyc += 29;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[4] = 0x000001FA;
                p.r[31] = 0x801183F0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80128148; return;
            }
            0x801183F0 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                cur_pc = 0x801183F4;
            }
            0x801183F4 => {
                cyc += 5;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80118AFC; return; }
                cur_pc = 0x80118408;
            }
            0x80118408 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x80118440;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x80118440 => {
                cyc += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[6].wrapping_add(0x00000060);
                p.r[31] = 0x8011849C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8011849C => {
                cyc += 24;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000060));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000064));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000038));
                p.r[2] = p.r[2] << 16;
                p.r[3] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x801184FC;
            }
            0x801184FC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000038));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF290));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118520 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0xFFFFD200;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0x00000800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x8011855C;
            }
            0x8011855C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80118A80; return;
            }
            0x80118568 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18];
                p.r[31] = 0x80118594;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80118594 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[16] = p.r[2];
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[31] = 0x801185B8;
                p.r[4] = p.r[4].wrapping_add(0x000000A4);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x801185B8 => {
                cyc += 2;
                p.r[31] = 0x801185C0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x801185C0 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x801185EC } else { 0x801185E4 };
            }
            0x801185E4 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x801185EC;
            }
            0x801185EC => {
                cyc += 2;
                p.r[31] = 0x801185F4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801185f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801185F4 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x8011861C } else { 0x80118618 };
            }
            0x80118618 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x8011861C;
            }
            0x8011861C => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8479 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x80118674;
            }
            0x80118674 => {
                cyc += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80118A80; return;
            }
            0x80118680 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0xFFFFE380;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0x00000400;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8481 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x801186BC;
            }
            0x801186BC => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80118A80; return;
            }
            0x801186C8 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18];
                p.r[31] = 0x801186F4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801186F4 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118718;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80118718 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x80118744 } else { 0x8011873C };
            }
            0x8011873C => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x80118744;
            }
            0x80118744 => {
                cyc += 2;
                p.r[31] = 0x8011874C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8011874C => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80118774 } else { 0x80118770 };
            }
            0x80118770 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80118774;
            }
            0x80118774 => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -3999 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x801187CC;
            }
            0x801187CC => {
                cyc += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80118A80; return;
            }
            0x801187D8 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0x00002E00;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x80118A80; return; }
                cur_pc = 0x80118814;
            }
            0x80118814 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80118A80; return;
            }
            0x80118820 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18];
                p.r[31] = 0x8011884C;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8011884C => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118870;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80118870 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x8011889C } else { 0x80118894 };
            }
            0x80118894 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x8011889C;
            }
            0x8011889C => {
                cyc += 2;
                p.r[31] = 0x801188A4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801188A4 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801188CC; return; }
                cur_pc = 0x801188C8;
            }
            0x801188C8 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.cycles = cyc; p.pc = 0x801188CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801188cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801188CC => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80118A80 } else { 0x80118924 };
            }
            0x80118924 => {
                cyc += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x80118A80;
            }
            0x80118930 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0x000009C0;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0xFFFFFC00;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x80118A80 } else { 0x8011896C };
            }
            0x8011896C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x80118A80;
            }
            0x80118978 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18];
                p.r[31] = 0x801189A4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801189A4 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x801189C8;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x801189C8 => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x801189F4 } else { 0x801189EC };
            }
            0x801189EC => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x801189F4;
            }
            0x801189F4 => {
                cyc += 2;
                p.r[31] = 0x801189FC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801189FC => {
                cyc += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80118A24 } else { 0x80118A20 };
            }
            0x80118A20 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80118A24;
            }
            0x80118A24 => {
                cyc += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80118A80 } else { 0x80118A7C };
            }
            0x80118A7C => {
                cyc += 1;
                p.w32(p.r[6].wrapping_add(0x00000038), 0u32);
                cur_pc = 0x80118A80;
            }
            0x80118A80 => {
                cyc += 2;
                p.r[31] = 0x80118A88;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80118BBC; return;
            }
            0x80118A88 => {
                cyc += 29;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000064), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000068), p.r[2]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[4] = 0x000001FB;
                p.r[31] = 0x80118AFC;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80128148; return;
            }
            0x80118AFC => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118B20 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80118B3C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80118B3C => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80118B9C; return; }
                cur_pc = 0x80118B48;
            }
            0x80118B48 => {
                cyc += 2;
                p.r[31] = 0x80118B50;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80118B50 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFF2);
                cur_pc = if b_taken { 0x80118B88 } else { 0x80118B70 };
            }
            0x80118B70 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFEF);
                cur_pc = if b_taken { 0x80118B88 } else { 0x80118B7C };
            }
            0x80118B7C => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80118B8C } else { 0x80118B88 };
            }
            0x80118B88 => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x80118B8C;
            }
            0x80118B8C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x80118B9C; return; }
                cur_pc = 0x80118B48;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80118b9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80118B9C => {
                cyc += 8;
                p.r[2] = p.r[18];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118BBC => {
                cyc += 45;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[4];
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = p.r[2] << 3;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.w32(p.r[3].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0x000000C0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80118C70;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80118C70 => {
                cyc += 34;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[4] = p.r[3].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[3].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x80118CF8;
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x80118CF8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[18] = p.r[2];
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[31] = 0x80118D0C;
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x80118D0C => {
                cyc += 21;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[22] = p.r[2];
                p.r[16] = p.r[22].wrapping_sub(p.r[18]);
                p.r[2] = p.r[18].wrapping_add(p.r[22]);
                p.op_mult(p.r[16], p.r[16]);
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[4] = 0x00020000;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[4] = 0x00024000;
                p.r[8] = p.lo;
                p.r[4] = p.r[4].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80118D60;
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x80118D60 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80118D6C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80118D6C => {
                cyc += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[19] = 0x00000000;
                p.r[17] = 0x00000000;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80118DA0;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80118DA0 => {
                cyc += 2;
                p.r[31] = 0x80118DA8;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80118DA8 => {
                cyc += 3;
                p.r[21] = p.r[2];
                let b_taken = (p.r[21] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80118ECC; return; }
                cur_pc = 0x80118DB4;
            }
            0x80118DB4 => {
                cyc += 2;
                p.r[31] = 0x80118DBC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80118DBC => {
                cyc += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[7] = p.r[20].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000034));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000700));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[16] = p.r[6].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x80118DF0 } else { 0x80118DEC };
            }
            0x80118DEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80118DF0;
            }
            0x80118DF0 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80118DFC } else { 0x80118DF8 };
            }
            0x80118DF8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80118DFC;
            }
            0x80118DFC => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFF98;
                if b_taken { p.cycles = cyc; p.pc = 0x80118EB4; return; }
                cur_pc = 0x80118E0C;
            }
            0x80118E0C => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFF10;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80118E30;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80118E30 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r[20].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[2] = p.r[22].wrapping_add(0x00000098);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[19] = 0x00000001;
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000098);
                if b_taken { p.cycles = cyc; p.pc = 0x80118EB4; return; }
                cur_pc = 0x80118E90;
            }
            0x80118E90 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[23];
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[18];
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80118EB4;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80100398; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80118eb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80118EB4 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x80118ECC } else { 0x80118EC4 };
            }
            0x80118EC4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80118DB4; return; }
                cur_pc = 0x80118ECC;
            }
            0x80118ECC => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118EFC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118F18 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80118F38 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[4];
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = p.r[18] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[16] = 0x00000000;
                p.r[3] = 0x00000001;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[31] = 0x80118F84;
                p.cycles = cyc; p.pc = 0x80100478; return;
            }
            0x80118F84 => {
                cyc += 2;
                p.r[31] = 0x80118F8C;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x80118F8C => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) <= 0;
                cur_pc = if b_taken { 0x80119018 } else { 0x80118F98 };
            }
            0x80118F98 => {
                cyc += 2;
                p.r[31] = 0x80118FA0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80118FA0 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000005C4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80118FE4 } else { 0x80118FB4 };
            }
            0x80118FB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000060C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80118FE4 } else { 0x80118FC4 };
            }
            0x80118FC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000654)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80118FE4 } else { 0x80118FD4 };
            }
            0x80118FD4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000069C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80119008 } else { 0x80118FE4 };
            }
            0x80118FE4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000005CA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[19];
                p.r[5] = 0x00000001;
                cur_pc = if b_taken { 0x80119008 } else { 0x80118FFC };
            }
            0x80118FFC => {
                cyc += 3;
                p.r[6] = 0x00000004;
                p.r[31] = 0x80119008;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80119008 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80118F98 } else { 0x80119018 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80119018 => {
                cyc += 18;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = 0x00005DC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000000;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80119060;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80100398; return;
            }
            0x80119060 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119080 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119088 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119090 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000005B8), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011909C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x801190E8 } else { 0x801190AC };
            }
            0x801190AC => {
                cyc += 15;
                p.r[2] = p.r32(p.r[4]);
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = 0x00000C1F;
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801190E8;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801190E8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801190f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801190F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8011911C } else { 0x80119108 };
            }
            0x80119108 => {
                cyc += 5;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = 0x00000C1F;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8011911C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8011911C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011912C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011916C } else { 0x80119140 };
            }
            0x80119140 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011916C } else { 0x80119154 };
            }
            0x80119154 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879AC;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x8011916C;
            }
            0x8011916C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119174 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000198));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x801191A0 } else { 0x80119198 };
            }
            0x80119198 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                cur_pc = 0x801191A0;
            }
            0x801191A0 => {
                cyc += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000198));
                p.r[2] = 0x80180000;
                p.r[2] = 0x801879AC;
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801192AC; return; }
                cur_pc = 0x801191C4;
            }
            0x801191C4 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0x00000001;
                p.r[4] = 0x000002AC;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80119200;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80119200 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000198));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                p.r[31] = 0x80119218;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80119218 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80119230 } else { 0x80119220 };
            }
            0x80119220 => {
                cyc += 2;
                p.r[31] = 0x80119228;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80119228 => {
                cyc += 2;
                cur_pc = 0x80119238;
            }
            0x80119230 => {
                cyc += 2;
                p.r[31] = 0x80119238;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80119238 => {
                cyc += 2;
                p.r[31] = 0x80119240;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80119240 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011924C } else { 0x80119248 };
            }
            0x80119248 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011924C;
            }
            0x8011924C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801192AC; return; }
                cur_pc = 0x80119258;
            }
            0x80119258 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x80119264 } else { 0x80119260 };
            }
            0x80119260 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80119264;
            }
            0x80119264 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80119288; return; }
                cur_pc = 0x80119270;
            }
            0x80119270 => {
                cyc += 2;
                p.r[31] = 0x80119278;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119278(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80119278 => {
                cyc += 2;
                p.r[31] = 0x80119280;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80119280 => {
                cyc += 2;
                p.r[4] = 0x00000021;
                cur_pc = 0x8011929C;
            }
            0x80119288 => {
                cyc += 2;
                p.r[31] = 0x80119290;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80119290 => {
                cyc += 2;
                p.r[31] = 0x80119298;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80119298 => {
                cyc += 1;
                p.r[4] = 0x00000022;
                cur_pc = 0x8011929C;
            }
            0x8011929C => {
                cyc += 4;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801192AC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801192AC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801192C4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80119304 } else { 0x801192D8 };
            }
            0x801192D8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80119304 } else { 0x801192EC };
            }
            0x801192EC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879C0;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80119304;
            }
            0x80119304 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011930C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000019C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x80119330 } else { 0x80119328 };
            }
            0x80119328 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                cur_pc = 0x80119330;
            }
            0x80119330 => {
                cyc += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000019C));
                p.r[2] = 0x80180000;
                p.r[2] = 0x801879C0;
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011940C; return; }
                cur_pc = 0x80119354;
            }
            0x80119354 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0x00000001;
                p.r[4] = 0x000002B3;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80119390;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80119390 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000019C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                p.r[31] = 0x801193A8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801193A8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801193C0 } else { 0x801193B0 };
            }
            0x801193B0 => {
                cyc += 2;
                p.r[31] = 0x801193B8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801193B8 => {
                cyc += 2;
                cur_pc = 0x801193C8;
            }
            0x801193C0 => {
                cyc += 2;
                p.r[31] = 0x801193C8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801193C8 => {
                cyc += 2;
                p.r[31] = 0x801193D0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801193D0 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801193DC } else { 0x801193D8 };
            }
            0x801193D8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801193DC;
            }
            0x801193DC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8011940C } else { 0x801193E8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801193e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801193E8 => {
                cyc += 2;
                p.r[31] = 0x801193F0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801193F0 => {
                cyc += 2;
                p.r[31] = 0x801193F8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801193F8 => {
                cyc += 5;
                p.r[4] = 0x00000011;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x8011940C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011940C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119420 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80119460 } else { 0x80119434 };
            }
            0x80119434 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80119460 } else { 0x80119448 };
            }
            0x80119448 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879D4;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80119460;
            }
            0x80119460 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119468 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A0));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80119488;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124684; return;
            }
            0x80119488 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x80119518 } else { 0x80119490 };
            }
            0x80119490 => {
                cyc += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000001A0));
                p.r[2] = 0x80180000;
                p.r[2] = 0x801879D4;
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x80119518 } else { 0x801194B4 };
            }
            0x801194B4 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0x00000001;
                p.r[4] = 0x000002AE;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x801194F0;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x801194F0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001A0));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0x00000001;
                cur_pc = if b_taken { 0x80119514 } else { 0x8011950C };
            }
            0x8011950C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                cur_pc = 0x80119514;
            }
            0x80119514 => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x80119518;
            }
            0x80119518 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119530 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005BC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80119574 } else { 0x80119540 };
            }
            0x80119540 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4]);
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = 0x0000029D;
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80119574;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80119574 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119584 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005BC), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119598 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801879E8;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[5], p.r[4]);
                p.r[2] = p.r32(p.r[5]);
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801195C0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879E8;
                cur_pc = 0x801195CC;
            }
            0x801195CC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801195F0; return; }
                cur_pc = 0x801195E4;
            }
            0x801195E4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[3]);
                p.cycles = cyc; p.pc = 0x80119604; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801195f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801195F0 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x801195CC; return; }
                cur_pc = 0x80119600;
            }
            0x80119600 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80119604;
            }
            0x80119604 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011960C => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[28].wrapping_add(0x000001B8), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011961C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4];
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80119688 } else { 0x80119634 };
            }
            0x80119634 => {
                cyc += 12;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187AD4;
                p.r[2] = p.r[3] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A98;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4], p.r[6]);
                p.w32(p.r[2], p.r[5]);
                p.r[4] = p.r32(p.r[4]);
                p.r[31] = 0x80119664;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x80119664 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x00000002;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[2], p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000614), p.r[4]);
                cur_pc = 0x80119688;
            }
            0x80119688 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119698 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.r[3] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005C4), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000005C8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005D0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005D4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005DC), 0u32);
                p.w8(p.r[28].wrapping_add(0x000005E0), p.r[2] as u8);
                p.w32(p.r[28].wrapping_add(0x000005E4), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005C4), p.r[3]);
                cur_pc = 0x801196EC;
            }
            0x801196EC => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x801196F8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x801196F8 => {
                cyc += 28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00007D04), p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00007B12), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BA6), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BA7), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BA8), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BA9), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BAA), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007BAB), 0u32 as u8);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x801196EC } else { 0x80119768 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80119768 => {
                cyc += 2;
                p.r[31] = 0x80119770;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119848; return;
            }
            0x80119770 => {
                cyc += 4;
                p.r[18] = 0x80180000;
                p.r[18] = 0x80180FE0;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80180FD8;
                cur_pc = 0x80119780;
            }
            0x80119780 => {
                cyc += 4;
                p.r[4] = 0x00000001;
                p.r[5] = p.r[17] << 16;
                p.r[31] = 0x80119790;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011D600; return;
            }
            0x80119790 => {
                cyc += 7;
                p.w32(p.r[16], 0u32);
                p.w32(p.r[18], 0u32);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80119780 } else { 0x801197AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801197AC => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000650), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000654), 0u32);
                p.r[31] = 0x801197BC;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011A268; return;
            }
            0x801197BC => {
                cyc += 4;
                p.r[2] = 0x00000090;
                p.w32(p.r[28].wrapping_add(0x00000630), p.r[2]);
                p.r[31] = 0x801197CC;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112820; return;
            }
            0x801197CC => {
                cyc += 2;
                p.r[31] = 0x801197D4;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x801197D4 => {
                cyc += 2;
                p.r[31] = 0x801197DC;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138898; return;
            }
            0x801197DC => {
                cyc += 10;
                p.r[4] = 0xFFFFFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879FC;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005F0), p.r[2]);
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                cur_pc = 0x80119804;
            }
            0x80119804 => {
                cyc += 5;
                p.w32(p.r[3], p.r[4]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80119804 } else { 0x80119818 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80119818 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119834 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1].wrapping_add(0x00000FA0), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119848 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[6] = 0xFFFFFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80187A5C;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.cycles = cyc; p.pc = 0x8011986C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011986c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011986C => {
                cyc += 7;
                p.w32(p.r[3], p.r[7]);
                p.w32(p.r[5], p.r[6]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011986C } else { 0x80119888 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80119888 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018D650;
                cur_pc = 0x80119898;
            }
            0x80119898 => {
                cyc += 5;
                p.w32(p.r[3], p.r[5]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80119898 } else { 0x801198AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801198AC => {
                cyc += 1;
                p.r[2] = 0x00000814;
                cur_pc = 0x801198B0;
            }
            0x801198B0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF8320), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7EC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801198B0 } else { 0x801198C8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801198C8 => {
                cyc += 1;
                p.r[2] = 0x000042A0;
                cur_pc = 0x801198CC;
            }
            0x801198CC => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF93AC), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7AC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801198CC } else { 0x801198E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801198E4 => {
                cyc += 2;
                p.r[31] = 0x801198EC;
                p.cycles = cyc; p.pc = 0x8010EE58; return;
            }
            0x801198EC => {
                cyc += 6;
                p.w32(p.r[28].wrapping_add(0x00000648), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000614), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000650), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000654), 0u32);
                p.r[31] = 0x80119904;
                p.cycles = cyc; p.pc = 0x80124EF8; return;
            }
            0x80119904 => {
                cyc += 2;
                p.r[31] = 0x8011990C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011990C => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80119928 } else { 0x80119918 };
            }
            0x80119918 => {
                cyc += 2;
                p.r[31] = 0x80119920;
                p.cycles = cyc; p.pc = 0x80115C84; return;
            }
            0x80119920 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80119948;
            }
            0x80119928 => {
                cyc += 2;
                p.r[31] = 0x80119930;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80119930 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80119948 } else { 0x8011993C };
            }
            0x8011993C => {
                cyc += 2;
                p.r[31] = 0x80119944;
                p.cycles = cyc; p.pc = 0x80117944; return;
            }
            0x80119944 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80119948;
            }
            0x80119948 => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x00000644), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011995C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80119980;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014E7C8; return;
            }
            0x80119980 => {
                cyc += 2;
                p.r[31] = 0x80119988;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FC5C4; return;
            }
            0x80119988 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801199CC; return; }
                cur_pc = 0x80119998;
            }
            0x80119998 => {
                cyc += 4;
                p.r[18] = 0x80180000;
                p.r[18] = 0x80187A98;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80187AD4;
                cur_pc = 0x801199A8;
            }
            0x801199A8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = p.r32(p.r[18]);
                p.r[31] = 0x801199B8;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801246A8; return;
            }
            0x801199B8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x801199CC; return; }
                cur_pc = 0x801199A8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801199cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801199CC => {
                cyc += 2;
                p.r[31] = 0x801199D4;
                p.cycles = cyc; p.pc = 0x800D1C0C; return;
            }
            0x801199D4 => {
                cyc += 2;
                p.r[31] = 0x801199DC;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801199DC => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80119A14 } else { 0x801199E8 };
            }
            0x801199E8 => {
                cyc += 2;
                p.r[31] = 0x801199F0;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x801199F0 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000005;
                p.r[31] = 0x80119A00;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x80119A00 => {
                cyc += 2;
                p.r[31] = 0x80119A08;
                p.cycles = cyc; p.pc = 0x800D1B74; return;
            }
            0x80119A08 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000006;
                cur_pc = 0x80119A84;
            }
            0x80119A14 => {
                cyc += 2;
                p.r[31] = 0x80119A1C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80119A1C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80119A54 } else { 0x80119A28 };
            }
            0x80119A28 => {
                cyc += 2;
                p.r[31] = 0x80119A30;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x80119A30 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000002;
                p.r[31] = 0x80119A40;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x80119A40 => {
                cyc += 2;
                p.r[31] = 0x80119A48;
                p.cycles = cyc; p.pc = 0x800D1B74; return;
            }
            0x80119A48 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000003;
                cur_pc = 0x80119A84;
            }
            0x80119A54 => {
                cyc += 2;
                p.r[31] = 0x80119A5C;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x80119A5C => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000001;
                p.r[31] = 0x80119A6C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x80119A6C => {
                cyc += 2;
                p.r[31] = 0x80119A74;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D1B94; return;
            }
            0x80119A74 => {
                cyc += 2;
                p.r[31] = 0x80119A7C;
                p.cycles = cyc; p.pc = 0x800D1B84; return;
            }
            0x80119A7C => {
                cyc += 2;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000004;
                cur_pc = 0x80119A84;
            }
            0x80119A84 => {
                cyc += 2;
                p.r[31] = 0x80119A8C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x80119A8C => {
                cyc += 4;
                p.r[16] = 0x00000000;
                p.r[4] = 0xFFFFFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879FC;
                cur_pc = 0x80119A9C;
            }
            0x80119A9C => {
                cyc += 5;
                p.w32(p.r[3], p.r[4]);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80119A9C } else { 0x80119AB0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80119AB0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000644));
                                let b_taken = p.r[2] == p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x80119C64; return; }
                cur_pc = 0x80119AC0;
            }
            0x80119AC0 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000644), p.r[19]);
                p.r[31] = 0x80119ACC;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D3914; return;
            }
            0x80119ACC => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x000000AF;
                p.r[6] = 0x000000AF;
                p.r[31] = 0x80119AE0;
                p.r[7] = 0x000000AF;
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119ae0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80119AE0 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80119AF4;
                p.r[7] = 0x0000003B;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80119AF4 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80119B08;
                p.r[7] = 0x00000012;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80119B08 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80119B1C;
                p.r[7] = 0x00000015;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80119B1C => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000004B;
                p.r[7] = 0x0000004B;
                p.r[16] = 0x0000004B;
                p.r[31] = 0x80119B38;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80119B38 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x0000004B;
                p.r[7] = 0x0000004B;
                p.r[31] = 0x80119B50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80119B50 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x0000004B;
                p.r[7] = 0x0000004B;
                p.r[31] = 0x80119B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80119B68 => {
                cyc += 4;
                p.r[3] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80119C38; return; }
                cur_pc = 0x80119B78;
            }
            0x80119B78 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF2B0));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119B90 => {
                cyc += 2;
                p.r[31] = 0x80119B98;
                p.cycles = cyc; p.pc = 0x80119D08; return;
            }
            0x80119B98 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BA0 => {
                cyc += 2;
                p.r[31] = 0x80119BA8;
                p.cycles = cyc; p.pc = 0x80119D4C; return;
            }
            0x80119BA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BB0 => {
                cyc += 2;
                p.r[31] = 0x80119BB8;
                p.cycles = cyc; p.pc = 0x80119D90; return;
            }
            0x80119BB8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BC0 => {
                cyc += 2;
                p.r[31] = 0x80119BC8;
                p.cycles = cyc; p.pc = 0x80119DDC; return;
            }
            0x80119BC8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BD0 => {
                cyc += 2;
                p.r[31] = 0x80119BD8;
                p.cycles = cyc; p.pc = 0x80119E24; return;
            }
            0x80119BD8 => {
                cyc += 2;
                p.r[31] = 0x80119BE0;
                p.cycles = cyc; p.pc = 0x800D6E4C; return;
            }
            0x80119BE0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BE8 => {
                cyc += 2;
                p.r[31] = 0x80119BF0;
                p.cycles = cyc; p.pc = 0x80119E6C; return;
            }
            0x80119BF0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119BF8 => {
                cyc += 2;
                p.r[31] = 0x80119C00;
                p.cycles = cyc; p.pc = 0x80119EB4; return;
            }
            0x80119C00 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80119C40; return;
            }
            0x80119C08 => {
                cyc += 2;
                p.r[31] = 0x80119C10;
                p.cycles = cyc; p.pc = 0x80119F4C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119c10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80119C10 => {
                cyc += 2;
                cur_pc = 0x80119C40;
            }
            0x80119C18 => {
                cyc += 2;
                p.r[31] = 0x80119C20;
                p.cycles = cyc; p.pc = 0x80119F94; return;
            }
            0x80119C20 => {
                cyc += 2;
                cur_pc = 0x80119C40;
            }
            0x80119C28 => {
                cyc += 2;
                p.r[31] = 0x80119C30;
                p.cycles = cyc; p.pc = 0x80119FDC; return;
            }
            0x80119C30 => {
                cyc += 2;
                cur_pc = 0x80119C40;
            }
            0x80119C38 => {
                cyc += 2;
                p.r[31] = 0x80119C40;
                p.cycles = cyc; p.pc = 0x80119EFC; return;
            }
            0x80119C40 => {
                cyc += 2;
                p.r[31] = 0x80119C48;
                p.cycles = cyc; p.pc = 0x800D43DC; return;
            }
            0x80119C48 => {
                cyc += 2;
                p.r[31] = 0x80119C50;
                p.cycles = cyc; p.pc = 0x800D5484; return;
            }
            0x80119C50 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000005C8), 0u32);
                p.r[31] = 0x80119C5C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80115310; return;
            }
            0x80119C5C => {
                cyc += 2;
                cur_pc = 0x80119C6C;
            }
            0x80119C64 => {
                cyc += 2;
                p.r[31] = 0x80119C6C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80119C6C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000658), 0u32);
                p.r[31] = 0x80119C78;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80119C78 => {
                cyc += 2;
                p.r[31] = 0x80119C80;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138898; return;
            }
            0x80119C80 => {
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
            0x80119CA0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80119CB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80155888; return;
            }
            0x80119CB8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181024;
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80119CF0 } else { 0x80119CD8 };
            }
            0x80119CD8 => {
                cyc += 2;
                p.r[31] = 0x80119CE0;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80119CE0 => {
                cyc += 4;
                p.w32(p.r[16], p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80119CF0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801562D4; return;
            }
            0x80119CF0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80119D08 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x00000068;
                p.r[5] = 0x00000058;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119D24;
                p.r[6] = 0x00000048;
                p.cycles = cyc; p.pc = 0x8015659C; return;
            }
            0x80119D24 => {
                cyc += 2;
                p.r[31] = 0x80119D2C;
                p.cycles = cyc; p.pc = 0x80101B58; return;
            }
            0x80119D2C => {
                cyc += 2;
                p.r[31] = 0x80119D34;
                p.cycles = cyc; p.pc = 0x80100FE4; return;
            }
            0x80119D34 => {
                cyc += 2;
                p.r[31] = 0x80119D3C;
                p.cycles = cyc; p.pc = 0x80100488; return;
            }
            0x80119D3C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119d4c(p: &mut Psx) {
    match p.pc {
            0x80119D4C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x00000064;
                p.r[5] = 0x00000064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119D68;
                p.r[6] = 0x0000005D;
                p.pc = 0x8015659C; return;
            }
            0x80119D68 => {
                p.cycles += 2;
                p.r[31] = 0x80119D70;
                p.pc = 0x80101CDC; return;
            }
            0x80119D70 => {
                p.cycles += 2;
                p.r[31] = 0x80119D78;
                p.pc = 0x801010CC; return;
            }
            0x80119D78 => {
                p.cycles += 2;
                p.r[31] = 0x80119D80;
                p.pc = 0x80100590; return;
            }
            0x80119D80 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119D90 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x00000000;
                p.r[5] = 0x0000003D;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119DAC;
                p.r[6] = 0x00000048;
                p.pc = 0x8015659C; return;
            }
            0x80119DAC => {
                p.cycles += 2;
                p.r[31] = 0x80119DB4;
                p.pc = 0x80101E9C; return;
            }
            0x80119DB4 => {
                p.cycles += 2;
                p.r[31] = 0x80119DBC;
                p.pc = 0x801011B4; return;
            }
            0x80119DBC => {
                p.cycles += 2;
                p.r[31] = 0x80119DC4;
                p.pc = 0x80100698; return;
            }
            0x80119DC4 => {
                p.cycles += 2;
                p.r[31] = 0x80119DCC;
                p.pc = 0x80116310; return;
            }
            0x80119DCC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119DDC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x0000003C;
                p.r[5] = 0x0000002D;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119DFC;
                p.r[6] = 0x00000014;
                p.pc = 0x8015659C; return;
            }
            0x80119DFC => {
                p.cycles += 2;
                p.r[31] = 0x80119E04;
                p.pc = 0x8010202C; return;
            }
            0x80119E04 => {
                p.cycles += 2;
                p.r[31] = 0x80119E0C;
                p.pc = 0x8010129C; return;
            }
            0x80119E0C => {
                p.cycles += 2;
                p.r[31] = 0x80119E14;
                p.pc = 0x801007A0; return;
            }
            0x80119E14 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119E24 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x00000050;
                p.r[5] = 0x00000069;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119E44;
                p.r[6] = 0x0000006E;
                p.pc = 0x8015659C; return;
            }
            0x80119E44 => {
                p.cycles += 2;
                p.r[31] = 0x80119E4C;
                p.pc = 0x801021B8; return;
            }
            0x80119E4C => {
                p.cycles += 2;
                p.r[31] = 0x80119E54;
                p.pc = 0x80101384; return;
            }
            0x80119E54 => {
                p.cycles += 2;
                p.r[31] = 0x80119E5C;
                p.pc = 0x801008A8; return;
            }
            0x80119E5C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119E6C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x00000032;
                p.r[5] = 0x0000003C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119E8C;
                p.r[6] = 0x00000041;
                p.pc = 0x8015659C; return;
            }
            0x80119E8C => {
                p.cycles += 2;
                p.r[31] = 0x80119E94;
                p.pc = 0x8010236C; return;
            }
            0x80119E94 => {
                p.cycles += 2;
                p.r[31] = 0x80119E9C;
                p.pc = 0x8010146C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80119e9c(p: &mut Psx) {
    match p.pc {
            0x80119E9C => {
                p.cycles += 2;
                p.r[31] = 0x80119EA4;
                p.pc = 0x801009B0; return;
            }
            0x80119EA4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119EB4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119ED4;
                p.r[6] = 0x00000000;
                p.pc = 0x8015659C; return;
            }
            0x80119ED4 => {
                p.cycles += 2;
                p.r[31] = 0x80119EDC;
                p.pc = 0x801024F0; return;
            }
            0x80119EDC => {
                p.cycles += 2;
                p.r[31] = 0x80119EE4;
                p.pc = 0x80101554; return;
            }
            0x80119EE4 => {
                p.cycles += 2;
                p.r[31] = 0x80119EEC;
                p.pc = 0x80100ABC; return;
            }
            0x80119EEC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119EFC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x0000008F;
                p.r[5] = 0x0000006F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119F1C;
                p.r[6] = 0x00000050;
                p.pc = 0x8015659C; return;
            }
            0x80119F1C => {
                p.cycles += 2;
                p.r[31] = 0x80119F24;
                p.pc = 0x801026AC; return;
            }
            0x80119F24 => {
                p.cycles += 2;
                p.r[31] = 0x80119F2C;
                p.pc = 0x8010163C; return;
            }
            0x80119F2C => {
                p.cycles += 2;
                p.r[31] = 0x80119F34;
                p.pc = 0x80100BC4; return;
            }
            0x80119F34 => {
                p.cycles += 6;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000005C8), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119F4C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119F5C;
                p.r[4] = 0x00000000;
                p.pc = 0x8014E7C8; return;
            }
            0x80119F5C => {
                p.cycles += 4;
                p.r[4] = 0x0000006A;
                p.r[5] = 0x000000B4;
                p.r[31] = 0x80119F6C;
                p.r[6] = 0x000000DA;
                p.pc = 0x8015659C; return;
            }
            0x80119F6C => {
                p.cycles += 2;
                p.r[31] = 0x80119F74;
                p.pc = 0x80102814; return;
            }
            0x80119F74 => {
                p.cycles += 2;
                p.r[31] = 0x80119F7C;
                p.pc = 0x80101724; return;
            }
            0x80119F7C => {
                p.cycles += 2;
                p.r[31] = 0x80119F84;
                p.pc = 0x80100CCC; return;
            }
            0x80119F84 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80119F94 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119FA4;
                p.r[4] = 0x00000000;
                p.pc = 0x8014E7C8; return;
            }
            0x80119FA4 => {
                p.cycles += 4;
                p.r[4] = 0x0000006E;
                p.r[5] = 0x0000006E;
                p.r[31] = 0x80119FB4;
                p.r[6] = 0x00000064;
                p.pc = 0x8015659C; return;
            }
            0x80119FB4 => {
                p.cycles += 2;
                p.r[31] = 0x80119FBC;
                p.pc = 0x80102994; return;
            }
            0x80119FBC => {
                p.cycles += 2;
                p.r[31] = 0x80119FC4;
                p.pc = 0x8010180C; return;
            }
            0x80119FC4 => {
                p.cycles += 2;
                p.r[31] = 0x80119FCC;
                p.pc = 0x80100DD4; return;
            }
            0x80119FCC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80119fdc(p: &mut Psx) {
    match p.pc {
            0x80119FDC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119FEC;
                p.r[4] = 0x00000000;
                p.pc = 0x8014E7C8; return;
            }
            0x80119FEC => {
                p.cycles += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000014;
                p.r[31] = 0x80119FFC;
                p.r[6] = 0x00000000;
                p.pc = 0x8015659C; return;
            }
            0x80119FFC => {
                p.cycles += 2;
                p.r[31] = 0x8011A004;
                p.pc = 0x80102B08; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

