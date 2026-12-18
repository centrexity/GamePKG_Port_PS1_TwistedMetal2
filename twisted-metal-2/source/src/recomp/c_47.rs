// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80119A5C {
        if v_pc >= 0x80118E30 && v_pc <= 0x80119060 { f_80118e30(p); return; }
        if v_pc >= 0x80119080 && v_pc <= 0x80119220 { f_80119080(p); return; }
        if v_pc >= 0x80119228 && v_pc <= 0x801192EC { f_80119228(p); return; }
        if v_pc >= 0x80119304 && v_pc <= 0x80119434 { f_80119304(p); return; }
        if v_pc >= 0x80119448 && v_pc <= 0x80119600 { f_80119448(p); return; }
        if v_pc >= 0x80119604 && v_pc <= 0x80119818 { f_80119604(p); return; }
        if v_pc >= 0x80119834 && v_pc <= 0x80119948 { f_80119834(p); return; }
        if v_pc >= 0x8011995C && v_pc <= 0x80119A54 { f_8011995c(p); return; }
    } else {
        if v_pc >= 0x80119A5C && v_pc <= 0x80119B98 { f_80119a5c(p); return; }
        if v_pc >= 0x80119BA0 && v_pc <= 0x80119C38 { f_80119ba0(p); return; }
        if v_pc >= 0x80119C40 && v_pc <= 0x80119D68 { f_80119c40(p); return; }
        if v_pc >= 0x80119D70 && v_pc <= 0x80119E6C { f_80119d70(p); return; }
        if v_pc >= 0x80119E8C && v_pc <= 0x80119F84 { f_80119e8c(p); return; }
        if v_pc >= 0x80119F94 && v_pc <= 0x8011A07C { f_80119f94(p); return; }
        if v_pc >= 0x8011A084 && v_pc <= 0x8011A188 { f_8011a084(p); return; }
        if v_pc >= 0x8011A198 && v_pc <= 0x8011A314 { f_8011a198(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80118e30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80118E30 => {
                p.cycles += 24;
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
                p.r[19] = 0u32 | 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000098);
                p.pc = if b_taken { 0x80118EB4 } else { 0x80118E90 };
            }
            0x80118E90 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80118EB4;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x80100398;
                return;
            }
            0x80118EB4 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x80118ECC } else { 0x80118EC4 };
            }
            0x80118EC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80118DB4 } else { 0x80118ECC };
                if b_taken { return; }
            }
            0x80118ECC => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x80118EFC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80118F18 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80118F38 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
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
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[31] = 0x80118F84;
                p.pc = 0x80100478;
                return;
            }
            0x80118F84 => {
                p.cycles += 2;
                p.r[31] = 0x80118F8C;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x80118F8C => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) <= 0;
                p.pc = if b_taken { 0x80119018 } else { 0x80118F98 };
            }
            0x80118F98 => {
                p.cycles += 2;
                p.r[31] = 0x80118FA0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80118FA0 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000005C4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118FE4 } else { 0x80118FB4 };
            }
            0x80118FB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000060C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118FE4 } else { 0x80118FC4 };
            }
            0x80118FC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000654)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118FE4 } else { 0x80118FD4 };
            }
            0x80118FD4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000069C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80119008 } else { 0x80118FE4 };
            }
            0x80118FE4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000005CA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[19];
                p.r[5] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80119008 } else { 0x80118FFC };
            }
            0x80118FFC => {
                p.cycles += 3;
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x80119008;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x80119008 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118F98 } else { 0x80119018 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119018 => {
                p.cycles += 18;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = 0u32 | 0x5DC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x80119060;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x80100398;
                return;
            }
            0x80119060 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119080(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119080 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119088 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119090 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000005B8), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011909C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801190E8 } else { 0x801190AC };
            }
            0x801190AC => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0xC1F;
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801190E8;
                p.pc = 0x80124384;
                return;
            }
            0x801190E8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801190F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8011911C } else { 0x80119108 };
            }
            0x80119108 => {
                p.cycles += 5;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = 0u32 | 0xC1F;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011911C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x8011911C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011912C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011916C } else { 0x80119140 };
            }
            0x80119140 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011916C } else { 0x80119154 };
            }
            0x80119154 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079AC);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x8011916C;
            }
            0x8011916C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119174 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000198));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801191A0 } else { 0x80119198 };
            }
            0x80119198 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                p.pc = 0x801191A0;
            }
            0x801191A0 => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000198));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000079AC);
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801192AC } else { 0x801191C4 };
                if b_taken { return; }
            }
            0x801191C4 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x2AC;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80119200;
                p.pc = 0x80124384;
                return;
            }
            0x80119200 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000198));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                p.r[31] = 0x80119218;
                p.pc = 0x800D1C18;
                return;
            }
            0x80119218 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80119230 } else { 0x80119220 };
                if b_taken { return; }
            }
            0x80119220 => {
                p.cycles += 2;
                p.r[31] = 0x80119228;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119228(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119228 => {
                p.cycles += 2;
                p.pc = 0x80119238;
            }
            0x80119230 => {
                p.cycles += 2;
                p.r[31] = 0x80119238;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80119238 => {
                p.cycles += 2;
                p.r[31] = 0x80119240;
                p.pc = 0x800D3590;
                return;
            }
            0x80119240 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011924C } else { 0x80119248 };
            }
            0x80119248 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011924C;
            }
            0x8011924C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801192AC } else { 0x80119258 };
            }
            0x80119258 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80119264 } else { 0x80119260 };
            }
            0x80119260 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80119264;
            }
            0x80119264 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80119288 } else { 0x80119270 };
            }
            0x80119270 => {
                p.cycles += 2;
                p.r[31] = 0x80119278;
                p.pc = 0x800D3590;
                return;
            }
            0x80119278 => {
                p.cycles += 2;
                p.r[31] = 0x80119280;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80119280 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x21;
                p.pc = 0x8011929C;
            }
            0x80119288 => {
                p.cycles += 2;
                p.r[31] = 0x80119290;
                p.pc = 0x800D3590;
                return;
            }
            0x80119290 => {
                p.cycles += 2;
                p.r[31] = 0x80119298;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80119298 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x22;
                p.pc = 0x8011929C;
            }
            0x8011929C => {
                p.cycles += 4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801192AC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801192AC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801192C4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80119304 } else { 0x801192D8 };
                if b_taken { return; }
            }
            0x801192D8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80119304 } else { 0x801192EC };
                if b_taken { return; }
            }
            0x801192EC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079C0);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80119304;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119304(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119304 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011930C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000019C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80119330 } else { 0x80119328 };
            }
            0x80119328 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                p.pc = 0x80119330;
            }
            0x80119330 => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000019C));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000079C0);
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011940C } else { 0x80119354 };
            }
            0x80119354 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x2B3;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80119390;
                p.pc = 0x80124384;
                return;
            }
            0x80119390 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000019C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                p.r[31] = 0x801193A8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801193A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801193C0 } else { 0x801193B0 };
            }
            0x801193B0 => {
                p.cycles += 2;
                p.r[31] = 0x801193B8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x801193B8 => {
                p.cycles += 2;
                p.pc = 0x801193C8;
            }
            0x801193C0 => {
                p.cycles += 2;
                p.r[31] = 0x801193C8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801193C8 => {
                p.cycles += 2;
                p.r[31] = 0x801193D0;
                p.pc = 0x800D3590;
                return;
            }
            0x801193D0 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801193DC } else { 0x801193D8 };
            }
            0x801193D8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801193DC;
            }
            0x801193DC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011940C } else { 0x801193E8 };
            }
            0x801193E8 => {
                p.cycles += 2;
                p.r[31] = 0x801193F0;
                p.pc = 0x800D3590;
                return;
            }
            0x801193F0 => {
                p.cycles += 2;
                p.r[31] = 0x801193F8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801193F8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x11;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8011940C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011940C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119420 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80119460 } else { 0x80119434 };
                if b_taken { return; }
            }
            0x80119434 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80119460 } else { 0x80119448 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119448 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079D4);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80119460;
            }
            0x80119460 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119468 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A0));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80119488;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124684;
                return;
            }
            0x80119488 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80119518 } else { 0x80119490 };
            }
            0x80119490 => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000001A0));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000079D4);
                p.r[3] = p.r[5] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80119518 } else { 0x801194B4 };
            }
            0x801194B4 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x2AE;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x801194F0;
                p.pc = 0x80124384;
                return;
            }
            0x801194F0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001A0));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80119514 } else { 0x8011950C };
            }
            0x8011950C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                p.pc = 0x80119514;
            }
            0x80119514 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80119518;
            }
            0x80119518 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119530 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005BC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80119574 } else { 0x80119540 };
            }
            0x80119540 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x29D;
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80119574;
                p.pc = 0x80124384;
                return;
            }
            0x80119574 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119584 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005BC), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119598 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000079E8);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801195C0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079E8);
                p.pc = 0x801195CC;
            }
            0x801195CC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801195F0 } else { 0x801195E4 };
            }
            0x801195E4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.pc = 0x80119604;
                return;
            }
            0x801195F0 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801195CC } else { 0x80119600 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119600 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119604;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119604(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119604 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011960C => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[28].wrapping_add(0x000001B8), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011961C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80119688 } else { 0x80119634 };
            }
            0x80119634 => {
                p.cycles += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007AD4);
                p.r[2] = p.r[3] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A98);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[5]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[31] = 0x80119664;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x80119664 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0u32 | 0x2;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000614), p.r[4]);
                p.pc = 0x80119688;
            }
            0x80119688 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119698 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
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
                p.pc = 0x801196EC;
            }
            0x801196EC => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x801196F8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x801196F8 => {
                p.cycles += 28;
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
                p.pc = if b_taken { 0x801196EC } else { 0x80119768 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119768 => {
                p.cycles += 2;
                p.r[31] = 0x80119770;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119848;
                return;
            }
            0x80119770 => {
                p.cycles += 4;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00000FE0);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00000FD8);
                p.pc = 0x80119780;
            }
            0x80119780 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = p.r[17] << 16;
                p.r[31] = 0x80119790;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8011D600;
                return;
            }
            0x80119790 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[18].wrapping_add(0x00000000), 0u32);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80119780 } else { 0x801197AC };
                if p.cycles >= p.next_event { return; }
            }
            0x801197AC => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000650), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000654), 0u32);
                p.r[31] = 0x801197BC;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8011A268;
                return;
            }
            0x801197BC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x90;
                p.w32(p.r[28].wrapping_add(0x00000630), p.r[2]);
                p.r[31] = 0x801197CC;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112820;
                return;
            }
            0x801197CC => {
                p.cycles += 2;
                p.r[31] = 0x801197D4;
                p.pc = 0x801551E8;
                return;
            }
            0x801197D4 => {
                p.cycles += 2;
                p.r[31] = 0x801197DC;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138898;
                return;
            }
            0x801197DC => {
                p.cycles += 10;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079FC);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005F0), p.r[2]);
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                p.pc = 0x80119804;
            }
            0x80119804 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80119804 } else { 0x80119818 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119818 => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119834(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119834 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1].wrapping_add(0x00000FA0), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119848 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00007A5C);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.pc = 0x8011986C;
            }
            0x8011986C => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[7]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[6]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011986C } else { 0x80119888 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119888 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFD650);
                p.pc = 0x80119898;
            }
            0x80119898 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80119898 } else { 0x801198AC };
                if p.cycles >= p.next_event { return; }
            }
            0x801198AC => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x814;
                p.pc = 0x801198B0;
            }
            0x801198B0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF8320), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7EC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801198B0 } else { 0x801198C8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801198C8 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x42A0;
                p.pc = 0x801198CC;
            }
            0x801198CC => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF93AC), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7AC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801198CC } else { 0x801198E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801198E4 => {
                p.cycles += 2;
                p.r[31] = 0x801198EC;
                p.pc = 0x8010EE58;
                return;
            }
            0x801198EC => {
                p.cycles += 6;
                p.w32(p.r[28].wrapping_add(0x00000648), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000614), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000650), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000654), 0u32);
                p.r[31] = 0x80119904;
                p.pc = 0x80124EF8;
                return;
            }
            0x80119904 => {
                p.cycles += 2;
                p.r[31] = 0x8011990C;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011990C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80119928 } else { 0x80119918 };
            }
            0x80119918 => {
                p.cycles += 2;
                p.r[31] = 0x80119920;
                p.pc = 0x80115C84;
                return;
            }
            0x80119920 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80119948;
            }
            0x80119928 => {
                p.cycles += 2;
                p.r[31] = 0x80119930;
                p.pc = 0x80129AF8;
                return;
            }
            0x80119930 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80119948 } else { 0x8011993C };
            }
            0x8011993C => {
                p.cycles += 2;
                p.r[31] = 0x80119944;
                p.pc = 0x80117944;
                return;
            }
            0x80119944 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80119948;
            }
            0x80119948 => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x00000644), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011995c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011995C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80119980;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x8014E7C8;
                return;
            }
            0x80119980 => {
                p.cycles += 2;
                p.r[31] = 0x80119988;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FC5C4;
                return;
            }
            0x80119988 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801199CC } else { 0x80119998 };
            }
            0x80119998 => {
                p.cycles += 4;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00007A98);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00007AD4);
                p.pc = 0x801199A8;
            }
            0x801199A8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[31] = 0x801199B8;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = 0x801246A8;
                return;
            }
            0x801199B8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801199A8 } else { 0x801199CC };
                if p.cycles >= p.next_event { return; }
            }
            0x801199CC => {
                p.cycles += 2;
                p.r[31] = 0x801199D4;
                p.pc = 0x800D1C0C;
                return;
            }
            0x801199D4 => {
                p.cycles += 2;
                p.r[31] = 0x801199DC;
                p.pc = 0x800D1C18;
                return;
            }
            0x801199DC => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80119A14 } else { 0x801199E8 };
            }
            0x801199E8 => {
                p.cycles += 2;
                p.r[31] = 0x801199F0;
                p.pc = 0x800D19E0;
                return;
            }
            0x801199F0 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x5;
                p.r[31] = 0x80119A00;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119CA0;
                return;
            }
            0x80119A00 => {
                p.cycles += 2;
                p.r[31] = 0x80119A08;
                p.pc = 0x800D1B74;
                return;
            }
            0x80119A08 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.pc = 0x80119A84;
                return;
            }
            0x80119A14 => {
                p.cycles += 2;
                p.r[31] = 0x80119A1C;
                p.pc = 0x800D1C18;
                return;
            }
            0x80119A1C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80119A54 } else { 0x80119A28 };
            }
            0x80119A28 => {
                p.cycles += 2;
                p.r[31] = 0x80119A30;
                p.pc = 0x800D19E0;
                return;
            }
            0x80119A30 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[31] = 0x80119A40;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119CA0;
                return;
            }
            0x80119A40 => {
                p.cycles += 2;
                p.r[31] = 0x80119A48;
                p.pc = 0x800D1B74;
                return;
            }
            0x80119A48 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x80119A84;
                return;
            }
            0x80119A54 => {
                p.cycles += 2;
                p.r[31] = 0x80119A5C;
                p.pc = 0x800D19E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119a5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119A5C => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x80119A6C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119CA0;
                return;
            }
            0x80119A6C => {
                p.cycles += 2;
                p.r[31] = 0x80119A74;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D1B94;
                return;
            }
            0x80119A74 => {
                p.cycles += 2;
                p.r[31] = 0x80119A7C;
                p.pc = 0x800D1B84;
                return;
            }
            0x80119A7C => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x80119A84;
            }
            0x80119A84 => {
                p.cycles += 2;
                p.r[31] = 0x80119A8C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80119CA0;
                return;
            }
            0x80119A8C => {
                p.cycles += 4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079FC);
                p.pc = 0x80119A9C;
            }
            0x80119A9C => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80119A9C } else { 0x80119AB0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80119AB0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000644));
                                let b_taken = p.r[2] == p.r[19];
                p.pc = if b_taken { 0x80119C64 } else { 0x80119AC0 };
                if b_taken { return; }
            }
            0x80119AC0 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000644), p.r[19]);
                p.r[31] = 0x80119ACC;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D3914;
                return;
            }
            0x80119ACC => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0xAF;
                p.r[6] = 0u32 | 0xAF;
                p.r[31] = 0x80119AE0;
                p.r[7] = 0u32 | 0xAF;
                p.pc = 0x80153964;
                return;
            }
            0x80119AE0 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80119AF4;
                p.r[7] = 0u32 | 0x3B;
                p.pc = 0x801536F4;
                return;
            }
            0x80119AF4 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80119B08;
                p.r[7] = 0u32 | 0x12;
                p.pc = 0x801536F4;
                return;
            }
            0x80119B08 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80119B1C;
                p.r[7] = 0u32 | 0x15;
                p.pc = 0x801536F4;
                return;
            }
            0x80119B1C => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x4B;
                p.r[7] = 0u32 | 0x4B;
                p.r[16] = 0u32 | 0x4B;
                p.r[31] = 0x80119B38;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x80119B38 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x4B;
                p.r[7] = 0u32 | 0x4B;
                p.r[31] = 0x80119B50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x80119B50 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0x4B;
                p.r[7] = 0u32 | 0x4B;
                p.r[31] = 0x80119B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x80119B68 => {
                p.cycles += 4;
                p.r[3] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80119C38 } else { 0x80119B78 };
                if b_taken { return; }
            }
            0x80119B78 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF2B0));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80119B90 => {
                p.cycles += 2;
                p.r[31] = 0x80119B98;
                p.pc = 0x80119D08;
                return;
            }
            0x80119B98 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119ba0(p: &mut Psx) {
    match p.pc {
            0x80119BA0 => {
                p.cycles += 2;
                p.r[31] = 0x80119BA8;
                p.pc = 0x80119D4C;
                return;
            }
            0x80119BA8 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119BB0 => {
                p.cycles += 2;
                p.r[31] = 0x80119BB8;
                p.pc = 0x80119D90;
                return;
            }
            0x80119BB8 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119BC0 => {
                p.cycles += 2;
                p.r[31] = 0x80119BC8;
                p.pc = 0x80119DDC;
                return;
            }
            0x80119BC8 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119BD0 => {
                p.cycles += 2;
                p.r[31] = 0x80119BD8;
                p.pc = 0x80119E24;
                return;
            }
            0x80119BD8 => {
                p.cycles += 2;
                p.r[31] = 0x80119BE0;
                p.pc = 0x800D6E4C;
                return;
            }
            0x80119BE0 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119BE8 => {
                p.cycles += 2;
                p.r[31] = 0x80119BF0;
                p.pc = 0x80119E6C;
                return;
            }
            0x80119BF0 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119BF8 => {
                p.cycles += 2;
                p.r[31] = 0x80119C00;
                p.pc = 0x80119EB4;
                return;
            }
            0x80119C00 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119C08 => {
                p.cycles += 2;
                p.r[31] = 0x80119C10;
                p.pc = 0x80119F4C;
                return;
            }
            0x80119C10 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119C18 => {
                p.cycles += 2;
                p.r[31] = 0x80119C20;
                p.pc = 0x80119F94;
                return;
            }
            0x80119C20 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119C28 => {
                p.cycles += 2;
                p.r[31] = 0x80119C30;
                p.pc = 0x80119FDC;
                return;
            }
            0x80119C30 => {
                p.cycles += 2;
                p.pc = 0x80119C40;
                return;
            }
            0x80119C38 => {
                p.cycles += 2;
                p.r[31] = 0x80119C40;
                p.pc = 0x80119EFC;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80119c40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119C40 => {
                p.cycles += 2;
                p.r[31] = 0x80119C48;
                p.pc = 0x800D43DC;
                return;
            }
            0x80119C48 => {
                p.cycles += 2;
                p.r[31] = 0x80119C50;
                p.pc = 0x800D5484;
                return;
            }
            0x80119C50 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000005C8), 0u32);
                p.r[31] = 0x80119C5C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80115310;
                return;
            }
            0x80119C5C => {
                p.cycles += 2;
                p.pc = 0x80119C6C;
            }
            0x80119C64 => {
                p.cycles += 2;
                p.r[31] = 0x80119C6C;
                p.pc = 0x801019DC;
                return;
            }
            0x80119C6C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000658), 0u32);
                p.r[31] = 0x80119C78;
                p.pc = 0x801551E8;
                return;
            }
            0x80119C78 => {
                p.cycles += 2;
                p.r[31] = 0x80119C80;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138898;
                return;
            }
            0x80119C80 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119CA0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80119CB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80155888;
                return;
            }
            0x80119CB8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001024);
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80119CF0 } else { 0x80119CD8 };
            }
            0x80119CD8 => {
                p.cycles += 2;
                p.r[31] = 0x80119CE0;
                p.pc = 0x8014952C;
                return;
            }
            0x80119CE0 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80119CF0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801562D4;
                return;
            }
            0x80119CF0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119D08 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0u32 | 0x68;
                p.r[5] = 0u32 | 0x58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119D24;
                p.r[6] = 0u32 | 0x48;
                p.pc = 0x8015659C;
                return;
            }
            0x80119D24 => {
                p.cycles += 2;
                p.r[31] = 0x80119D2C;
                p.pc = 0x80101B58;
                return;
            }
            0x80119D2C => {
                p.cycles += 2;
                p.r[31] = 0x80119D34;
                p.pc = 0x80100FE4;
                return;
            }
            0x80119D34 => {
                p.cycles += 2;
                p.r[31] = 0x80119D3C;
                p.pc = 0x80100488;
                return;
            }
            0x80119D3C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119D4C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0u32 | 0x64;
                p.r[5] = 0u32 | 0x64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119D68;
                p.r[6] = 0u32 | 0x5D;
                p.pc = 0x8015659C;
                return;
            }
            0x80119D68 => {
                p.cycles += 2;
                p.r[31] = 0x80119D70;
                p.pc = 0x80101CDC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80119d70(p: &mut Psx) {
    match p.pc {
            0x80119D70 => {
                p.cycles += 2;
                p.r[31] = 0x80119D78;
                p.pc = 0x801010CC;
                return;
            }
            0x80119D78 => {
                p.cycles += 2;
                p.r[31] = 0x80119D80;
                p.pc = 0x80100590;
                return;
            }
            0x80119D80 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119D90 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3D;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), 0u32 as u8);
                p.r[31] = 0x80119DAC;
                p.r[6] = 0u32 | 0x48;
                p.pc = 0x8015659C;
                return;
            }
            0x80119DAC => {
                p.cycles += 2;
                p.r[31] = 0x80119DB4;
                p.pc = 0x80101E9C;
                return;
            }
            0x80119DB4 => {
                p.cycles += 2;
                p.r[31] = 0x80119DBC;
                p.pc = 0x801011B4;
                return;
            }
            0x80119DBC => {
                p.cycles += 2;
                p.r[31] = 0x80119DC4;
                p.pc = 0x80100698;
                return;
            }
            0x80119DC4 => {
                p.cycles += 2;
                p.r[31] = 0x80119DCC;
                p.pc = 0x80116310;
                return;
            }
            0x80119DCC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119DDC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x3C;
                p.r[5] = 0u32 | 0x2D;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119DFC;
                p.r[6] = 0u32 | 0x14;
                p.pc = 0x8015659C;
                return;
            }
            0x80119DFC => {
                p.cycles += 2;
                p.r[31] = 0x80119E04;
                p.pc = 0x8010202C;
                return;
            }
            0x80119E04 => {
                p.cycles += 2;
                p.r[31] = 0x80119E0C;
                p.pc = 0x8010129C;
                return;
            }
            0x80119E0C => {
                p.cycles += 2;
                p.r[31] = 0x80119E14;
                p.pc = 0x801007A0;
                return;
            }
            0x80119E14 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119E24 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x50;
                p.r[5] = 0u32 | 0x69;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119E44;
                p.r[6] = 0u32 | 0x6E;
                p.pc = 0x8015659C;
                return;
            }
            0x80119E44 => {
                p.cycles += 2;
                p.r[31] = 0x80119E4C;
                p.pc = 0x801021B8;
                return;
            }
            0x80119E4C => {
                p.cycles += 2;
                p.r[31] = 0x80119E54;
                p.pc = 0x80101384;
                return;
            }
            0x80119E54 => {
                p.cycles += 2;
                p.r[31] = 0x80119E5C;
                p.pc = 0x801008A8;
                return;
            }
            0x80119E5C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119E6C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x32;
                p.r[5] = 0u32 | 0x3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119E8C;
                p.r[6] = 0u32 | 0x41;
                p.pc = 0x8015659C;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80119e8c(p: &mut Psx) {
    match p.pc {
            0x80119E8C => {
                p.cycles += 2;
                p.r[31] = 0x80119E94;
                p.pc = 0x8010236C;
                return;
            }
            0x80119E94 => {
                p.cycles += 2;
                p.r[31] = 0x80119E9C;
                p.pc = 0x8010146C;
                return;
            }
            0x80119E9C => {
                p.cycles += 2;
                p.r[31] = 0x80119EA4;
                p.pc = 0x801009B0;
                return;
            }
            0x80119EA4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119EB4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119ED4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015659C;
                return;
            }
            0x80119ED4 => {
                p.cycles += 2;
                p.r[31] = 0x80119EDC;
                p.pc = 0x801024F0;
                return;
            }
            0x80119EDC => {
                p.cycles += 2;
                p.r[31] = 0x80119EE4;
                p.pc = 0x80101554;
                return;
            }
            0x80119EE4 => {
                p.cycles += 2;
                p.r[31] = 0x80119EEC;
                p.pc = 0x80100ABC;
                return;
            }
            0x80119EEC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119EFC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x8F;
                p.r[5] = 0u32 | 0x6F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[28].wrapping_add(0x0000065C), p.r[2] as u8);
                p.r[31] = 0x80119F1C;
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x8015659C;
                return;
            }
            0x80119F1C => {
                p.cycles += 2;
                p.r[31] = 0x80119F24;
                p.pc = 0x801026AC;
                return;
            }
            0x80119F24 => {
                p.cycles += 2;
                p.r[31] = 0x80119F2C;
                p.pc = 0x8010163C;
                return;
            }
            0x80119F2C => {
                p.cycles += 2;
                p.r[31] = 0x80119F34;
                p.pc = 0x80100BC4;
                return;
            }
            0x80119F34 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000005C8), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119F4C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119F5C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014E7C8;
                return;
            }
            0x80119F5C => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x6A;
                p.r[5] = 0u32 | 0xB4;
                p.r[31] = 0x80119F6C;
                p.r[6] = 0u32 | 0xDA;
                p.pc = 0x8015659C;
                return;
            }
            0x80119F6C => {
                p.cycles += 2;
                p.r[31] = 0x80119F74;
                p.pc = 0x80102814;
                return;
            }
            0x80119F74 => {
                p.cycles += 2;
                p.r[31] = 0x80119F7C;
                p.pc = 0x80101724;
                return;
            }
            0x80119F7C => {
                p.cycles += 2;
                p.r[31] = 0x80119F84;
                p.pc = 0x80100CCC;
                return;
            }
            0x80119F84 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80119f94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80119F94 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119FA4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014E7C8;
                return;
            }
            0x80119FA4 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x6E;
                p.r[5] = 0u32 | 0x6E;
                p.r[31] = 0x80119FB4;
                p.r[6] = 0u32 | 0x64;
                p.pc = 0x8015659C;
                return;
            }
            0x80119FB4 => {
                p.cycles += 2;
                p.r[31] = 0x80119FBC;
                p.pc = 0x80102994;
                return;
            }
            0x80119FBC => {
                p.cycles += 2;
                p.r[31] = 0x80119FC4;
                p.pc = 0x8010180C;
                return;
            }
            0x80119FC4 => {
                p.cycles += 2;
                p.r[31] = 0x80119FCC;
                p.pc = 0x80100DD4;
                return;
            }
            0x80119FCC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80119FDC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80119FEC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014E7C8;
                return;
            }
            0x80119FEC => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x14;
                p.r[31] = 0x80119FFC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015659C;
                return;
            }
            0x80119FFC => {
                p.cycles += 2;
                p.r[31] = 0x8011A004;
                p.pc = 0x80102B08;
                return;
            }
            0x8011A004 => {
                p.cycles += 2;
                p.r[31] = 0x8011A00C;
                p.pc = 0x801018F4;
                return;
            }
            0x8011A00C => {
                p.cycles += 2;
                p.r[31] = 0x8011A014;
                p.pc = 0x80100EDC;
                return;
            }
            0x8011A014 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A024 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005DC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.r[31] = 0x8011A03C;
                p.pc = 0x801551E8;
                return;
            }
            0x8011A03C => {
                p.cycles += 2;
                p.r[31] = 0x8011A044;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138898;
                return;
            }
            0x8011A044 => {
                p.cycles += 2;
                p.r[31] = 0x8011A04C;
                p.pc = 0x80124B80;
                return;
            }
            0x8011A04C => {
                p.cycles += 2;
                p.r[31] = 0x8011A054;
                p.pc = 0x8014B3E0;
                return;
            }
            0x8011A054 => {
                p.cycles += 2;
                p.r[31] = 0x8011A05C;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011A05C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x8011A084 } else { 0x8011A068 };
                if b_taken { return; }
            }
            0x8011A068 => {
                p.cycles += 5;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF8B8C));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011A084 } else { 0x8011A07C };
                if b_taken { return; }
            }
            0x8011A07C => {
                p.cycles += 2;
                p.r[31] = 0x8011A084;
                p.pc = 0x800F6080;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a084(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A084 => {
                p.cycles += 2;
                p.r[31] = 0x8011A08C;
                p.pc = 0x8011A198;
                return;
            }
            0x8011A08C => {
                p.cycles += 2;
                p.r[31] = 0x8011A094;
                p.pc = 0x80108CF0;
                return;
            }
            0x8011A094 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011A0A0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8011A0A0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011A0AC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8011A0AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011A188 } else { 0x8011A0BC };
            }
            0x8011A0BC => {
                p.cycles += 7;
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005FC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x8011A0D8;
                p.pc = 0x80138888;
                return;
            }
            0x8011A0D8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8011A0F0 } else { 0x8011A0EC };
            }
            0x8011A0EC => {
                p.cycles += 1;
                p.on_break(0x8011A0EC);
                return;
            }
            0x8011A0F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011A108 } else { 0x8011A0FC };
            }
            0x8011A0FC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8011A108 } else { 0x8011A104 };
            }
            0x8011A104 => {
                p.cycles += 1;
                p.on_break(0x8011A104);
                return;
            }
            0x8011A108 => {
                p.cycles += 6;
                p.r[3] = p.hi;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007B10);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[3]);
                p.r[31] = 0x8011A120;
                p.r[5] = 0u32 | 0x7;
                p.pc = 0x800E7380;
                return;
            }
            0x8011A120 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011A124;
            }
            0x8011A124 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000FC0), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011A124 } else { 0x8011A140 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011A140 => {
                p.cycles += 2;
                p.r[31] = 0x8011A148;
                p.pc = 0x8011EFDC;
                return;
            }
            0x8011A148 => {
                p.cycles += 2;
                p.r[31] = 0x8011A150;
                p.pc = 0x8011EDD0;
                return;
            }
            0x8011A150 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011A188 } else { 0x8011A160 };
            }
            0x8011A160 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011A168;
            }
            0x8011A168 => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B5D), p.r[5] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011A168 } else { 0x8011A188 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011A188 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011a198(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011A198 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x8011A22C } else { 0x8011A1B8 };
            }
            0x8011A1B8 => {
                p.cycles += 3;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00007B10);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011A1C4;
            }
            0x8011A1C4 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007BA0));
                p.r[31] = 0x8011A1E4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FD550;
                return;
            }
            0x8011A1E4 => {
                p.cycles += 3;
                p.r[4] = p.r[16] << 16;
                p.r[31] = 0x8011A1F0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CBB0;
                return;
            }
            0x8011A1F0 => {
                p.cycles += 2;
                p.r[31] = 0x8011A1F8;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011A1F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011A214 } else { 0x8011A200 };
            }
            0x8011A200 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007C20));
                p.r[31] = 0x8011A214;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E7380;
                return;
            }
            0x8011A214 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011A1C4 } else { 0x8011A22C };
                if p.cycles >= p.next_event { return; }
            }
            0x8011A22C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A248 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8011A258;
                p.pc = 0x80115C84;
                return;
            }
            0x8011A258 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A268 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000640), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A274 => {
                p.cycles += 10;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00007B12), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011A29C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x8011A314 } else { 0x8011A2B4 };
            }
            0x8011A2B4 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00001004);
                p.r[2] = p.r[4] << 2;
                p.r[8] = p.r[2].wrapping_add(p.r[3]);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00007A98);
                p.pc = 0x8011A2CC;
            }
            0x8011A2CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[6];
                p.r[3] = p.r[5] << 2;
                p.pc = if b_taken { 0x8011A300 } else { 0x8011A2DC };
            }
            0x8011A2DC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A20);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[8].wrapping_add(0x00000000), p.r[6]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x8011A2F8;
                p.pc = 0x8011A3FC;
                return;
            }
            0x8011A2F8 => {
                p.cycles += 2;
                p.pc = 0x8011A314;
            }
            0x8011A300 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011A2CC } else { 0x8011A314 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011A314 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

