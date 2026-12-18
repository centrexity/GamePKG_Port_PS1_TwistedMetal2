// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801051B0 {
        if v_pc < 0x80104650 {
            if v_pc >= 0x80104008 && v_pc <= 0x801041B8 { f_80104008(p); return; }
            if v_pc >= 0x801041CC && v_pc <= 0x8010433C { f_801041cc(p); return; }
            if v_pc >= 0x80104358 && v_pc <= 0x80104534 { f_80104358(p); return; }
            if v_pc >= 0x80104540 && v_pc <= 0x80104648 { f_80104540(p); return; }
        } else {
            if v_pc >= 0x80104650 && v_pc <= 0x80104888 { f_80104650(p); return; }
            if v_pc >= 0x80104890 && v_pc <= 0x80104A30 { f_80104890(p); return; }
            if v_pc >= 0x80104A48 && v_pc <= 0x80104CCC { f_80104a48(p); return; }
            if v_pc >= 0x80104D14 && v_pc <= 0x80104EF4 { f_80104d14(p); return; }
            if v_pc >= 0x80104EFC && v_pc <= 0x801051A4 { f_80104efc(p); return; }
        }
    } else {
        if v_pc < 0x80105988 {
            if v_pc >= 0x801051B0 && v_pc <= 0x801053CC { f_801051b0(p); return; }
            if v_pc >= 0x801053D4 && v_pc <= 0x8010552C { f_801053d4(p); return; }
            if v_pc >= 0x80105534 && v_pc <= 0x801056A0 { f_80105534(p); return; }
            if v_pc >= 0x801056A8 && v_pc <= 0x80105804 { f_801056a8(p); return; }
            if v_pc >= 0x8010580C && v_pc <= 0x80105984 { f_8010580c(p); return; }
        } else {
            if v_pc >= 0x80105988 && v_pc <= 0x80105B14 { f_80105988(p); return; }
            if v_pc >= 0x80105B34 && v_pc <= 0x80105CC8 { f_80105b34(p); return; }
            if v_pc >= 0x80105CD0 && v_pc <= 0x80105E10 { f_80105cd0(p); return; }
            if v_pc >= 0x80105E20 && v_pc <= 0x80105F04 { f_80105e20(p); return; }
            if v_pc >= 0x80105F0C && v_pc <= 0x80105FC0 { f_80105f0c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80104008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104008 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[21] = p.r[17].wrapping_add(0x000006DC);
                p.r[22] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000007C8);
                p.r[30] = 0x00000014;
                p.r[8] = p.r[17].wrapping_add(0x0000009C);
                cur_pc = 0x80104060;
            }
            0x8010402C => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104040;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80104040 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[30] = p.r32(p.r[28].wrapping_add(0x00000570));
                p.r[21] = p.r[17].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[17].wrapping_add(0x00000044);
                p.r[18] = p.r[17].wrapping_add(0x00000808);
                p.r[8] = p.r[17].wrapping_add(0x0000006C);
                cur_pc = 0x80104060;
            }
            0x80104060 => {
                cyc += 11;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[23] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80104170 } else { 0x8010408C };
            }
            0x8010408C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x80104098;
                p.cycles = cyc; p.pc = 0x8011D854; return;
            }
            0x80104098 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80104170 } else { 0x801040A4 };
            }
            0x801040A4 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801040B8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x801040B8 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801040D4 } else { 0x801040C8 };
            }
            0x801040C8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x801040E0;
            }
            0x801040D4 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x801040E0;
            }
            0x801040E0 => {
                cyc += 4;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[19];
                p.r[31] = 0x801040F0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011EBE0; return;
            }
            0x801040F0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80104170 } else { 0x801040FC };
            }
            0x801040FC => {
                cyc += 2;
                p.r[31] = 0x80104104;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011EBAC; return;
            }
            0x80104104 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80104120 } else { 0x8010411C };
            }
            0x8010411C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80104120;
            }
            0x80104120 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80104170 } else { 0x8010412C };
            }
            0x8010412C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[3] = p.r[30].wrapping_add(0xFFFFFFF6);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[23] = 0x00000000;
                cur_pc = if b_taken { 0x80104170 } else { 0x80104148 };
            }
            0x80104148 => {
                cyc += 9;
                p.r[2] = 0x00000001;
                p.w16(p.r[18].wrapping_add(0x00000026), 0u32 as u16);
                p.w8(p.r[22].wrapping_add(0x0000001A), p.r[2] as u8);
                p.w8(p.r[22].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80104170 } else { 0x8010416C };
            }
            0x8010416C => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80104170;
            }
            0x80104170 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801041A0 } else { 0x80104184 };
            }
            0x80104184 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.cycles = cyc; p.pc = 0x801046C8; return;
            }
            0x801041A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x801041B8 } else { 0x801041B0 };
            }
            0x801041B0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x801041CC; return; }
                cur_pc = 0x801041B8;
            }
            0x801041B8 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[22].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000008;
                p.cycles = cyc; p.pc = if b_taken { 0x8010425C } else { 0x801041CC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801041cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801041CC => {
                cyc += 2;
                let b_taken = p.r[23] == p.r[16];
                p.r[2] = p.r[23] << 1;
                cur_pc = if b_taken { 0x801041EC } else { 0x801041D4 };
            }
            0x801041D4 => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x8010425C } else { 0x801041EC };
            }
            0x801041EC => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x801041FC;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x801073B4; return;
            }
            0x801041FC => {
                cyc += 3;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801046C8; return; }
                cur_pc = 0x80104208;
            }
            0x80104208 => {
                cyc += 2;
                let b_taken = p.r[23] != p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801046C8; return; }
                cur_pc = 0x80104210;
            }
            0x80104210 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801046C8; return; }
                cur_pc = 0x80104220;
            }
            0x80104220 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801046C8; return; }
                cur_pc = 0x80104230;
            }
            0x80104230 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801046C8; return; }
                cur_pc = 0x80104248;
            }
            0x80104248 => {
                cyc += 2;
                p.r[31] = 0x80104250;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D392C; return;
            }
            0x80104250 => {
                cyc += 3;
                p.w8(p.r[22].wrapping_add(0x0000001D), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x801046C8; return;
            }
            0x8010425C => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80104294 } else { 0x80104274 };
            }
            0x80104274 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80104294 } else { 0x80104284 };
            }
            0x80104284 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801042A0 } else { 0x80104294 };
            }
            0x80104294 => {
                cyc += 3;
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x801046C8; return;
            }
            0x801042A0 => {
                cyc += 4;
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[30] as u16);
                p.r[2] = if p.r[23] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80104688; return; }
                cur_pc = 0x801042B0;
            }
            0x801042B0 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF10C));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801042C8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x801042D4;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80105A7C; return;
            }
            0x801042D4 => {
                cyc += 2;
                p.r[2] = p.r[23] << 1;
                p.cycles = cyc; p.pc = 0x8010468C; return;
            }
            0x801042DC => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[23];
                p.r[31] = 0x801042EC;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x801052BC; return;
            }
            0x801042EC => {
                cyc += 2;
                p.r[2] = p.r[23] << 1;
                p.cycles = cyc; p.pc = 0x8010468C; return;
            }
            0x801042F4 => {
                cyc += 2;
                p.r[31] = 0x801042FC;
                p.cycles = cyc; p.pc = 0x80109F14; return;
            }
            0x801042FC => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[23] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x8010468C; return; }
                cur_pc = 0x80104308;
            }
            0x80104308 => {
                cyc += 13;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x0000488A), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = p.r[17] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80104358; return; }
                cur_pc = 0x8010433C;
            }
            0x8010433C => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184860;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000554));
                p.cycles = cyc; p.pc = 0x8010436C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104358(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104358 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184860;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000558));
                cur_pc = 0x8010436C;
            }
            0x8010436C => {
                cyc += 16;
                                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184860;
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[3] = 0x00000001;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801043D0 } else { 0x801043AC };
            }
            0x801043AC => {
                cyc += 9;
                p.w8(p.r[18].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000002C));
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x801043E0;
            }
            0x801043D0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000002C));
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000034));
                cur_pc = 0x801043E0;
            }
            0x801043E0 => {
                cyc += 11;
                                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80184860;
                p.r[16] = p.r[17] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0x00000008;
                p.r[31] = 0x8010440C;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010440C => {
                cyc += 6;
                p.r[4] = p.r32(p.r[16]);
                p.r[19] = p.r[21].wrapping_add(0x00000020);
                p.r[5] = p.r[19];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80104424;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80104424 => {
                cyc += 27;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r[17] << 1;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x00000190;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000488C), p.r[3] as u16);
                p.r[3] = 0x00000064;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000488E), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004894), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000048B4), p.r[4]);
                p.r[31] = 0x80104490;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80104490 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x801044A8 } else { 0x80104498 };
            }
            0x80104498 => {
                cyc += 2;
                p.r[31] = 0x801044A0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801044A0 => {
                cyc += 2;
                cur_pc = 0x801044B0;
            }
            0x801044A8 => {
                cyc += 2;
                p.r[31] = 0x801044B0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801044B0 => {
                cyc += 2;
                p.r[31] = 0x801044B8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801044B8 => {
                cyc += 2;
                p.r[31] = 0x801044C0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801044C0 => {
                cyc += 8;
                p.r[4] = 0x00000012;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x801044E0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D33FC; return;
            }
            0x801044E0 => {
                cyc += 2;
                p.r[2] = p.r[23] << 1;
                p.cycles = cyc; p.pc = 0x8010468C; return;
            }
            0x801044E8 => {
                cyc += 2;
                p.r[31] = 0x801044F0;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x801044F0 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80104518 } else { 0x801044FC };
            }
            0x801044FC => {
                cyc += 2;
                p.r[31] = 0x80104504;
                p.cycles = cyc; p.pc = 0x800D65EC; return;
            }
            0x80104504 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x80104518 } else { 0x80104510 };
            }
            0x80104510 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801045BC; return; }
                cur_pc = 0x80104518;
            }
            0x80104518 => {
                cyc += 2;
                p.r[31] = 0x80104520;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80104520 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80104558; return; }
                cur_pc = 0x8010452C;
            }
            0x8010452C => {
                cyc += 2;
                p.r[31] = 0x80104534;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80104534 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x80104558 } else { 0x80104540 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104540(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104540 => {
                cyc += 2;
                p.r[31] = 0x80104548;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80104548 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x801045B4 } else { 0x80104554 };
            }
            0x80104554 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x80104558;
            }
            0x80104558 => {
                cyc += 2;
                p.r[31] = 0x80104560;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80107B00; return;
            }
            0x80104560 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x8010468C; return; }
                cur_pc = 0x80104568;
            }
            0x80104568 => {
                cyc += 2;
                p.r[31] = 0x80104570;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80104570 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80104588 } else { 0x80104578 };
            }
            0x80104578 => {
                cyc += 2;
                p.r[31] = 0x80104580;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80104580 => {
                cyc += 2;
                cur_pc = 0x80104590;
            }
            0x80104588 => {
                cyc += 2;
                p.r[31] = 0x80104590;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80104590 => {
                cyc += 2;
                p.r[31] = 0x80104598;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80104598 => {
                cyc += 5;
                p.r[4] = 0x00000040;
                p.r[5] = 0x00000000;
                p.r[6] = p.r[2];
                p.r[31] = 0x801045AC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801045AC => {
                cyc += 2;
                p.r[2] = p.r[23] << 1;
                p.cycles = cyc; p.pc = 0x8010468C; return;
            }
            0x801045B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x8010468C; return; }
                cur_pc = 0x801045BC;
            }
            0x801045BC => {
                cyc += 2;
                p.r[31] = 0x801045C4;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D392C; return;
            }
            0x801045C4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801046C8; return;
            }
            0x801045CC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8010466C; return; }
                cur_pc = 0x801045DC;
            }
            0x801045DC => {
                cyc += 17;
                p.w8(p.r[18].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[3] = p.r[23] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                p.r[31] = 0x80104620;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80104620 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80104638 } else { 0x80104628 };
            }
            0x80104628 => {
                cyc += 2;
                p.r[31] = 0x80104630;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80104630 => {
                cyc += 2;
                cur_pc = 0x80104640;
            }
            0x80104638 => {
                cyc += 2;
                p.r[31] = 0x80104640;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80104640 => {
                cyc += 2;
                p.r[31] = 0x80104648;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80104648 => {
                cyc += 2;
                p.r[31] = 0x80104650;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104650(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104650 => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80104664;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80104664 => {
                cyc += 2;
                cur_pc = 0x80104670;
            }
            0x8010466C => {
                cyc += 1;
                p.w8(p.r[18].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x80104670;
            }
            0x80104670 => {
                cyc += 6;
                p.r[5] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                p.r[4] = p.r[17];
                p.r[6] = p.r[20] & 0xFF;
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x80104688;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x80109518; return;
            }
            0x80104688 => {
                cyc += 1;
                p.r[2] = p.r[23] << 1;
                cur_pc = 0x8010468C;
            }
            0x8010468C => {
                cyc += 10;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[22].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                let b_taken = p.r[23] == 0u32;
                cur_pc = if b_taken { 0x801046C8 } else { 0x801046B4 };
            }
            0x801046B4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                cur_pc = 0x801046C8;
            }
            0x801046C8 => {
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
            0x801046FC => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF50);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.r[22] = p.r[5];
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[16]);
                cur_pc = if b_taken { 0x80104784 } else { 0x80104738 };
            }
            0x80104738 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[20] = p.r[17].wrapping_add(0x0000014C);
                p.r[16] = p.r[17].wrapping_add(0x000006DC);
                p.r[8] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104758;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80104758 => {
                cyc += 11;
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[3] = p.r16(p.r[17]) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000007C8);
                p.r[19] = p.r[17].wrapping_add(0x0000009C);
                p.r[8] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = 0x801047CC;
            }
            0x80104784 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r[17].wrapping_add(0x000004FC);
                p.r[8] = p.r[17].wrapping_add(0x00000044);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801047A0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x801047A0 => {
                cyc += 11;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000570));
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                p.r[18] = p.r[17].wrapping_add(0x00000808);
                p.r[19] = p.r[17].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000032);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[8]);
                cur_pc = 0x801047CC;
            }
            0x801047CC => {
                cyc += 7;
                p.w16(p.r[29].wrapping_add(0x00000078), p.r[4] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                let b_taken = (p.r[3] as i32) > 0;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F3C; return; }
                cur_pc = 0x801047E8;
            }
            0x801047E8 => {
                cyc += 3;
                p.r[2] = 0x0000006B;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80104F3C; return; }
                cur_pc = 0x801047F4;
            }
            0x801047F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010481C } else { 0x80104804 };
            }
            0x80104804 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80104830 } else { 0x8010481C };
            }
            0x8010481C => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.w8(p.r[8].wrapping_add(0x0000001C), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80104F3C; return;
            }
            0x80104830 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFF9C);
                if b_taken { p.cycles = cyc; p.pc = 0x80104F3C; return; }
                cur_pc = 0x80104840;
            }
            0x80104840 => {
                cyc += 3;
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x8010484C;
            }
            0x8010484C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF134));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80104864 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80104EF0; return; }
                cur_pc = 0x80104880;
            }
            0x80104880 => {
                cyc += 2;
                p.r[31] = 0x80104888;
                p.r[6] = p.r[22] & 0xFF;
                p.cycles = cyc; p.pc = 0x801052BC; return;
            }
            0x80104888 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80104AC8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104890(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104890 => {
                cyc += 3;
                p.r[6] = p.r[22] & 0xFF;
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x801048B4 } else { 0x8010489C };
            }
            0x8010489C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x801048B4;
            }
            0x801048B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80104928 } else { 0x801048D0 };
            }
            0x801048D0 => {
                cyc += 2;
                p.r[31] = 0x801048D8;
                p.r[5] = 0x00000065;
                p.cycles = cyc; p.pc = 0x80109518; return;
            }
            0x801048D8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[31] = 0x801048F0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801048F0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80104908 } else { 0x801048F8 };
            }
            0x801048F8 => {
                cyc += 2;
                p.r[31] = 0x80104900;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80104900 => {
                cyc += 2;
                cur_pc = 0x80104910;
            }
            0x80104908 => {
                cyc += 2;
                p.r[31] = 0x80104910;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80104910 => {
                cyc += 2;
                p.r[31] = 0x80104918;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80104918 => {
                cyc += 2;
                p.r[31] = 0x80104920;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80104920 => {
                cyc += 2;
                p.r[4] = 0x00000014;
                p.cycles = cyc; p.pc = 0x80104ED8; return;
            }
            0x80104928 => {
                cyc += 2;
                let b_taken = p.r[6] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x80104930;
            }
            0x80104930 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80104EFC; return;
            }
            0x80104938 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[22] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80104EF4; return; }
                cur_pc = 0x80104954;
            }
            0x80104954 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104AC8; return; }
                cur_pc = 0x80104964;
            }
            0x80104964 => {
                cyc += 2;
                p.r[31] = 0x8010496C;
                p.cycles = cyc; p.pc = 0x80109F54; return;
            }
            0x8010496C => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80104AC8; return; }
                cur_pc = 0x80104978;
            }
            0x80104978 => {
                cyc += 11;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184A68;
                p.w8(p.r[19].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r[5] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[22] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801049C0 } else { 0x801049A4 };
            }
            0x801049A4 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17]) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004A7A), p.r[3] as u16);
                cur_pc = 0x801049C0;
            }
            0x801049C0 => {
                cyc += 17;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), p.r[8]);
                p.r[4] = p.r32(p.r[4]);
                p.r[3] = 0x0000003C;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004A78), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004A80), p.r[4]);
                p.cycles = cyc; p.pc = 0x80104AC8; return;
            }
            0x80104A04 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80104EF0; return; }
                cur_pc = 0x80104A20;
            }
            0x80104A20 => {
                cyc += 4;
                p.r[5] = p.r[22] & 0xFF;
                p.r[6] = 0x00000007;
                p.r[31] = 0x80104A30;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80104A30 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[31] = 0x80104A48;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104a48(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104A48 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80104A60 } else { 0x80104A50 };
            }
            0x80104A50 => {
                cyc += 2;
                p.r[31] = 0x80104A58;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80104A58 => {
                cyc += 2;
                cur_pc = 0x80104A68;
            }
            0x80104A60 => {
                cyc += 2;
                p.r[31] = 0x80104A68;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80104A68 => {
                cyc += 2;
                p.r[31] = 0x80104A70;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80104A70 => {
                cyc += 2;
                p.r[31] = 0x80104A78;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80104A78 => {
                cyc += 2;
                p.r[4] = 0x00000010;
                p.cycles = cyc; p.pc = 0x80104ED8; return;
            }
            0x80104A80 => {
                cyc += 2;
                p.r[31] = 0x80104A88;
                p.cycles = cyc; p.pc = 0x8011EDB8; return;
            }
            0x80104A88 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x80104A90;
            }
            0x80104A90 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x80104AA0;
            }
            0x80104AA0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80104EF0; return; }
                cur_pc = 0x80104ABC;
            }
            0x80104ABC => {
                cyc += 3;
                p.w8(p.r[18].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000078;
                p.w16(p.r[18].wrapping_add(0x00000034), p.r[2] as u16);
                cur_pc = 0x80104AC8;
            }
            0x80104AC8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80104F04; return;
            }
            0x80104AE0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC7C);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[22] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80104EF4; return; }
                cur_pc = 0x80104AFC;
            }
            0x80104AFC => {
                cyc += 20;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC7C);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                p.r[30] = p.r[16].wrapping_add(0x00000050);
                p.r[4] = p.r[30];
                p.r[23] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[5] = p.r[23];
                p.r[19] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[19];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104B4C;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80104B4C => {
                cyc += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r[30];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r[23];
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = 0xFFFFFF9C;
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[31] = 0x80104BA8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80104BA8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x80104BB4;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80104BB4 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x80104BC8;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x80104BC8 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[31] = 0x80104BDC;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80104BDC => {
                cyc += 9;
                p.r[4] = p.r[21];
                p.r[8] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[31] = 0x80104C00;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80104C00 => {
                cyc += 23;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[30];
                p.r[5] = p.r[23];
                p.r[6] = p.r[19];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80104C5C;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80104C5C => {
                cyc += 28;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B00;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r[8] << 16;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104CCC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x80104CCC => {
                cyc += 18;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[30];
                p.r[5] = p.r[23];
                p.r[6] = p.r[19];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104D14;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104d14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104D14 => {
                cyc += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0x0000000A;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B08;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[21];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19];
                p.r[31] = 0x80104D78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x80104D78 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80104D9C } else { 0x80104D84 };
            }
            0x80104D84 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x80104D9C;
            }
            0x80104D9C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[30];
                p.r[5] = p.r[23];
                p.r[6] = p.r[19];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104DD0;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80104DD0 => {
                cyc += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0x0000000A;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180AF8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[21];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19];
                p.r[31] = 0x80104E34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            0x80104E34 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80104E50 } else { 0x80104E40 };
            }
            0x80104E40 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x80104E50;
            }
            0x80104E50 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0x00000007;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80104E70;
                p.r[7] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D9AE0; return;
            }
            0x80104E70 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                                let b_taken = p.r[8] == 0u32;
                p.r[4] = 0x0000000D;
                cur_pc = if b_taken { 0x80104E8C } else { 0x80104E80 };
            }
            0x80104E80 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x80104EE0;
            }
            0x80104E8C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80104F04; return; }
                cur_pc = 0x80104E9C;
            }
            0x80104E9C => {
                cyc += 2;
                p.r[31] = 0x80104EA4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80104EA4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80104EBC } else { 0x80104EAC };
            }
            0x80104EAC => {
                cyc += 2;
                p.r[31] = 0x80104EB4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80104EB4 => {
                cyc += 2;
                cur_pc = 0x80104EC4;
            }
            0x80104EBC => {
                cyc += 2;
                p.r[31] = 0x80104EC4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80104EC4 => {
                cyc += 2;
                p.r[31] = 0x80104ECC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80104ECC => {
                cyc += 2;
                p.r[31] = 0x80104ED4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80104ED4 => {
                cyc += 1;
                p.r[4] = 0x0000000D;
                cur_pc = 0x80104ED8;
            }
            0x80104ED8 => {
                cyc += 2;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80104EE0;
            }
            0x80104EE0 => {
                cyc += 2;
                p.r[31] = 0x80104EE8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80104EE8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80104F04; return;
            }
            0x80104EF0 => {
                cyc += 1;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = 0x80104EF4;
            }
            0x80104EF4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80104F04 } else { 0x80104EFC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104efc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80104EFC => {
                cyc += 2;
                p.r[31] = 0x80104F04;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D392C; return;
            }
            0x80104F04 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[2] = p.r[22] & 0xFF;
                p.w8(p.r[8].wrapping_add(0x0000001C), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80104F30 } else { 0x80104F18 };
            }
            0x80104F18 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                p.r[2] = ((p.r[8] as i32) >> 1) as u32;
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                cur_pc = 0x80104F3C;
            }
            0x80104F30 => {
                cyc += 3;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000026), p.r[8] as u16);
                cur_pc = 0x80104F3C;
            }
            0x80104F3C => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[29] = p.r[29].wrapping_add(0x000000B0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80104F70 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.r[3] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                cur_pc = if b_taken { 0x80104FE0 } else { 0x80104FA8 };
            }
            0x80104FA8 => {
                cyc += 11;
                p.r[16] = p.r[3].wrapping_add(0x0000014C);
                p.r[17] = p.r[3].wrapping_add(0x000006DC);
                p.r[18] = p.r[3].wrapping_add(0x000007C8);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[4] = p.r16(p.r[3]) as u32;
                p.r[19] = p.r[3].wrapping_add(0x0000009C);
                p.r[20] = p.r[3].wrapping_add(0x00000114);
                p.r[21] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104FD4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80104FD4 => {
                cyc += 3;
                p.r[22] = p.r32(p.r[2].wrapping_add(0x00000090));
                cur_pc = 0x80105010;
            }
            0x80104FE0 => {
                cyc += 11;
                p.r[16] = p.r[3].wrapping_add(0x000004FC);
                p.r[17] = p.r[3].wrapping_add(0x0000071C);
                p.r[18] = p.r[3].wrapping_add(0x00000808);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[3].wrapping_add(0x0000006C);
                p.r[20] = p.r[3].wrapping_add(0x0000009C);
                p.r[21] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010500C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010500C => {
                cyc += 1;
                p.r[22] = p.r32(p.r[2].wrapping_add(0x00000030));
                cur_pc = 0x80105010;
            }
            0x80105010 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x80105034 } else { 0x80105024 };
            }
            0x80105024 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80105050 } else { 0x80105034 };
            }
            0x80105034 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                p.cycles = cyc; p.pc = 0x8010528C; return;
            }
            0x80105050 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80105078 } else { 0x80105060 };
            }
            0x80105060 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80105088;
            }
            0x80105078 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x80105088;
            }
            0x80105088 => {
                cyc += 21;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[16];
                p.r[19] = 0x00000001;
                p.r[2] = p.r[19].wrapping_sub(p.r[2]);
                p.w8(p.r[18].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x801050DC;
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801050DC => {
                cyc += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105130;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80105130 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x8010514C;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8010514C => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105168;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80105168 => {
                cyc += 6;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80105194 } else { 0x80105180 };
            }
            0x80105180 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0x00000004;
                cur_pc = 0x801051A4;
            }
            0x80105194 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0x00000000;
                cur_pc = 0x801051A4;
            }
            0x801051A4 => {
                cyc += 3;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x801051B0;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D7A4C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801051b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801051B0 => {
                cyc += 4;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[16];
                p.r[31] = 0x801051C0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801127E0; return;
            }
            0x801051C0 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[22] != p.r[2];
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x8010527C } else { 0x801051CC };
            }
            0x801051CC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                cur_pc = if b_taken { 0x80105278 } else { 0x801051DC };
            }
            0x801051DC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x801051F8;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801051F8 => {
                cyc += 29;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r[21] << 16;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0x00000004;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[10] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[16];
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[9] = p.r[9].wrapping_add(p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[9]);
                p.r[31] = 0x8010526C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D7A4C; return;
            }
            0x8010526C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80105278;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801127E0; return;
            }
            0x80105278 => {
                cyc += 1;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x8010527C;
            }
            0x8010527C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80105288 } else { 0x80105284 };
            }
            0x80105284 => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x80105288;
            }
            0x80105288 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000028), p.r[2] as u16);
                cur_pc = 0x8010528C;
            }
            0x8010528C => {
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
            0x801052BC => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[6];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                cur_pc = if b_taken { 0x80105324 } else { 0x801052F8 };
            }
            0x801052F8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19]) as u32;
                p.r[4] = p.r16(p.r[19]) as u32;
                p.r[22] = p.r[19].wrapping_add(0x0000014C);
                p.r[16] = p.r[19].wrapping_add(0x000006DC);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80105314;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80105314 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[19]) as u32;
                p.r[17] = p.r[19].wrapping_add(0x000007C8);
                p.r[23] = p.r[19].wrapping_add(0x0000009C);
                cur_pc = 0x8010534C;
            }
            0x80105324 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[19].wrapping_add(0x000004FC);
                p.r[16] = p.r[19].wrapping_add(0x0000071C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80105340;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80105340 => {
                cyc += 3;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[19].wrapping_add(0x00000808);
                p.r[23] = p.r[19].wrapping_add(0x0000006C);
                cur_pc = 0x8010534C;
            }
            0x8010534C => {
                cyc += 18;
                p.r[21] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000044)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.r[2] = 0x00000004;
                let b_taken = p.r[18] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                if b_taken { p.cycles = cyc; p.pc = 0x801055E8; return; }
                cur_pc = 0x80105394;
            }
            0x80105394 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801053B8 } else { 0x801053A0 };
            }
            0x801053A0 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x801056C8; return; }
                cur_pc = 0x801053A8;
            }
            0x801053A8 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801053F0; return; }
                cur_pc = 0x801053B0;
            }
            0x801053B0 => {
                cyc += 2;
                p.r[17] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80105A04; return;
            }
            0x801053B8 => {
                cyc += 3;
                p.r[2] = 0x00000064;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = if (p.r[18] as i32) < 101 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801057C4; return; }
                cur_pc = 0x801053C4;
            }
            0x801053C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x801053DC; return; }
                cur_pc = 0x801053CC;
            }
            0x801053CC => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x801054EC } else { 0x801053D4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801053d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801053D4 => {
                cyc += 2;
                p.r[17] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80105A04; return;
            }
            0x801053DC => {
                cyc += 3;
                p.r[2] = 0x00000066;
                let b_taken = p.r[18] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801058CC; return; }
                cur_pc = 0x801053E8;
            }
            0x801053E8 => {
                cyc += 2;
                p.r[17] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80105A04; return;
            }
            0x801053F0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x80105430 } else { 0x80105400 };
            }
            0x80105400 => {
                cyc += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105410;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80105410 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80105454;
            }
            0x80105430 => {
                cyc += 2;
                p.r[31] = 0x80105438;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80105438 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x80105454;
            }
            0x80105454 => {
                cyc += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105478;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA044; return;
            }
            0x80105478 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010549C } else { 0x8010548C };
            }
            0x8010548C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105A04; return; }
                cur_pc = 0x8010549C;
            }
            0x8010549C => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80105A4C; return; }
                cur_pc = 0x801054A4;
            }
            0x801054A4 => {
                cyc += 2;
                p.r[31] = 0x801054AC;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801054AC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x801054C4 } else { 0x801054B4 };
            }
            0x801054B4 => {
                cyc += 2;
                p.r[31] = 0x801054BC;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801054BC => {
                cyc += 2;
                cur_pc = 0x801054CC;
            }
            0x801054C4 => {
                cyc += 2;
                p.r[31] = 0x801054CC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801054CC => {
                cyc += 2;
                p.r[31] = 0x801054D4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801054D4 => {
                cyc += 2;
                p.r[31] = 0x801054DC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801054DC => {
                cyc += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0x0000000B;
                p.cycles = cyc; p.pc = 0x801059F4; return;
            }
            0x801054EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x8010552C } else { 0x801054FC };
            }
            0x801054FC => {
                cyc += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x8010550C;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x8010550C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.cycles = cyc; p.pc = 0x80105550; return;
            }
            0x8010552C => {
                cyc += 2;
                p.r[31] = 0x80105534;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105534(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105534 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x80105550;
            }
            0x80105550 => {
                cyc += 6;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000001E;
                cur_pc = if b_taken { 0x80105588 } else { 0x80105568 };
            }
            0x80105568 => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105580;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA2EC; return;
            }
            0x80105580 => {
                cyc += 2;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x801055A8;
            }
            0x80105588 => {
                cyc += 7;
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x801055A4;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA190; return;
            }
            0x801055A4 => {
                cyc += 1;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x801055A8;
            }
            0x801055A8 => {
                cyc += 4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801055C8 } else { 0x801055B8 };
            }
            0x801055B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105A04; return; }
                cur_pc = 0x801055C8;
            }
            0x801055C8 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80105A4C; return; }
                cur_pc = 0x801055D0;
            }
            0x801055D0 => {
                cyc += 2;
                p.r[31] = 0x801055D8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801055D8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x801059C0; return; }
                cur_pc = 0x801055E0;
            }
            0x801055E0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801059D0; return;
            }
            0x801055E8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010561C } else { 0x801055F8 };
            }
            0x801055F8 => {
                cyc += 9;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80105638;
            }
            0x8010561C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x80105638;
            }
            0x80105638 => {
                cyc += 7;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80105654;
                p.r[7] = 0x0000000F;
                p.cycles = cyc; p.pc = 0x800D9BE8; return;
            }
            0x80105654 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80105678 } else { 0x80105668 };
            }
            0x80105668 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105A04; return; }
                cur_pc = 0x80105678;
            }
            0x80105678 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80105A4C; return; }
                cur_pc = 0x80105680;
            }
            0x80105680 => {
                cyc += 2;
                p.r[31] = 0x80105688;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105688 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x801056A0 } else { 0x80105690 };
            }
            0x80105690 => {
                cyc += 2;
                p.r[31] = 0x80105698;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105698 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801056A8; return;
            }
            0x801056A0 => {
                cyc += 2;
                p.r[31] = 0x801056A8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801056a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801056A8 => {
                cyc += 2;
                p.r[31] = 0x801056B0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801056B0 => {
                cyc += 2;
                p.r[31] = 0x801056B8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801056B8 => {
                cyc += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x801059F4; return;
            }
            0x801056C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x80105708 } else { 0x801056D8 };
            }
            0x801056D8 => {
                cyc += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801056E8;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x801056E8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x8010572C;
            }
            0x80105708 => {
                cyc += 2;
                p.r[31] = 0x80105710;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80105710 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x8010572C;
            }
            0x8010572C => {
                cyc += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x00000007;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105750;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D9840; return;
            }
            0x80105750 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80105774 } else { 0x80105764 };
            }
            0x80105764 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105A04; return; }
                cur_pc = 0x80105774;
            }
            0x80105774 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80105A4C; return; }
                cur_pc = 0x8010577C;
            }
            0x8010577C => {
                cyc += 2;
                p.r[31] = 0x80105784;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105784 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8010579C } else { 0x8010578C };
            }
            0x8010578C => {
                cyc += 2;
                p.r[31] = 0x80105794;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105794 => {
                cyc += 2;
                cur_pc = 0x801057A4;
            }
            0x8010579C => {
                cyc += 2;
                p.r[31] = 0x801057A4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801057A4 => {
                cyc += 2;
                p.r[31] = 0x801057AC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801057AC => {
                cyc += 2;
                p.r[31] = 0x801057B4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801057B4 => {
                cyc += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x801059F4; return;
            }
            0x801057C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x80105804 } else { 0x801057D4 };
            }
            0x801057D4 => {
                cyc += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801057E4;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x801057E4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.cycles = cyc; p.pc = 0x80105828; return;
            }
            0x80105804 => {
                cyc += 2;
                p.r[31] = 0x8010580C;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010580c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010580C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x80105828;
            }
            0x80105828 => {
                cyc += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x00000007;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010584C;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D9AE0; return;
            }
            0x8010584C => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80105870 } else { 0x80105860 };
            }
            0x80105860 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105A04; return; }
                cur_pc = 0x80105870;
            }
            0x80105870 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80105A4C; return; }
                cur_pc = 0x80105878;
            }
            0x80105878 => {
                cyc += 2;
                p.r[31] = 0x80105880;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105880 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x80105898 } else { 0x80105888 };
            }
            0x80105888 => {
                cyc += 2;
                p.r[31] = 0x80105890;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105890 => {
                cyc += 2;
                cur_pc = 0x801058A0;
            }
            0x80105898 => {
                cyc += 2;
                p.r[31] = 0x801058A0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801058A0 => {
                cyc += 2;
                p.r[31] = 0x801058A8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801058A8 => {
                cyc += 2;
                p.r[31] = 0x801058B0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801058B0 => {
                cyc += 5;
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801058C4;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801058C4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80105A04; return;
            }
            0x801058CC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x8010590C } else { 0x801058DC };
            }
            0x801058DC => {
                cyc += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801058EC;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x801058EC => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80105930;
            }
            0x8010590C => {
                cyc += 2;
                p.r[31] = 0x80105914;
                p.r[6] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80105914 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x80105930;
            }
            0x80105930 => {
                cyc += 6;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000001E;
                cur_pc = if b_taken { 0x80105968 } else { 0x80105948 };
            }
            0x80105948 => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105960;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA2EC; return;
            }
            0x80105960 => {
                cyc += 2;
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x80105988; return;
            }
            0x80105968 => {
                cyc += 7;
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105984;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800DA190; return;
            }
            0x80105984 => {
                cyc += 1;
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x80105988; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105988(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105988 => {
                cyc += 4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801059A8 } else { 0x80105998 };
            }
            0x80105998 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80105A04 } else { 0x801059A8 };
            }
            0x801059A8 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80105A4C } else { 0x801059B0 };
            }
            0x801059B0 => {
                cyc += 2;
                p.r[31] = 0x801059B8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801059B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x801059D0 } else { 0x801059C0 };
            }
            0x801059C0 => {
                cyc += 2;
                p.r[31] = 0x801059C8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801059C8 => {
                cyc += 2;
                cur_pc = 0x801059D8;
            }
            0x801059D0 => {
                cyc += 2;
                p.r[31] = 0x801059D8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801059D8 => {
                cyc += 2;
                p.r[31] = 0x801059E0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801059E0 => {
                cyc += 2;
                p.r[31] = 0x801059E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801059E8 => {
                cyc += 3;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0x0000000F;
                cur_pc = 0x801059F4;
            }
            0x801059F4 => {
                cyc += 4;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x80105A04;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3398; return;
            }
            0x80105A04 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80105A4C } else { 0x80105A0C };
            }
            0x80105A0C => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[23].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[31] = 0x80105A1C;
                p.cycles = cyc; p.pc = 0x800DC308; return;
            }
            0x80105A1C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x80105A44 } else { 0x80105A38 };
            }
            0x80105A38 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                cur_pc = 0x80105A48;
            }
            0x80105A44 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80105A48;
            }
            0x80105A48 => {
                cyc += 1;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                cur_pc = 0x80105A4C;
            }
            0x80105A4C => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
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
            0x80105A7C => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF48);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[30]);
                p.r[30] = p.r[5];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                cur_pc = if b_taken { 0x80105AF8 } else { 0x80105AB8 };
            }
            0x80105AB8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[22]) as u32;
                p.r[4] = p.r16(p.r[22]) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105AD4;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80105AD4 => {
                cyc += 9;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000090));
                p.r[3] = p.r16(p.r[22]) as u32;
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r[22].wrapping_add(0x0000014C);
                p.r[18] = p.r[22].wrapping_add(0x000006DC);
                p.r[19] = p.r[22].wrapping_add(0x000007C8);
                p.cycles = cyc; p.pc = 0x80105B34; return;
            }
            0x80105AF8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105B14;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80105B14 => {
                cyc += 8;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000030));
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[22].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000006)) as u32;
                p.r[23] = p.r[22].wrapping_add(0x000004FC);
                p.r[18] = p.r[22].wrapping_add(0x0000071C);
                p.r[19] = p.r[22].wrapping_add(0x00000808);
                p.cycles = cyc; p.pc = 0x80105B34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105b34(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105B34 => {
                cyc += 11;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[4]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80107380; return; }
                cur_pc = 0x80105B60;
            }
            0x80105B60 => {
                cyc += 2;
                p.r[31] = 0x80105B68;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105B68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80105B80 } else { 0x80105B70 };
            }
            0x80105B70 => {
                cyc += 2;
                p.r[31] = 0x80105B78;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105B78 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                cur_pc = 0x80105B8C;
            }
            0x80105B80 => {
                cyc += 2;
                p.r[31] = 0x80105B88;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80105B88 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                cur_pc = 0x80105B8C;
            }
            0x80105B8C => {
                cyc += 14;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                p.r[17] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[17];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[16];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80105BC4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80105BC4 => {
                cyc += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[17];
                p.r[5] = p.r[16];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[7] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[16];
                p.r[2] = 0xFFFFFF9C;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[31] = 0x80105C24;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80105C24 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[31] = 0x80105C30;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80105C30 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[31] = 0x80105C44;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x80105C44 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[31] = 0x80105C58;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80105C58 => {
                cyc += 6;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0x00000080;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 129 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801063E4; return; }
                cur_pc = 0x80105C70;
            }
            0x80105C70 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                if b_taken { p.cycles = cyc; p.pc = 0x80105CF4; return; }
                cur_pc = 0x80105C78;
            }
            0x80105C78 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 65 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80105F0C; return; }
                cur_pc = 0x80105C80;
            }
            0x80105C80 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x80105CBC } else { 0x80105C88 };
            }
            0x80105C88 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 33 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80105E7C; return; }
                cur_pc = 0x80105C90;
            }
            0x80105C90 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x80105CA8 } else { 0x80105C98 };
            }
            0x80105C98 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80105D60; return; }
                cur_pc = 0x80105CA0;
            }
            0x80105CA0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105CA8 => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x80105E98; return; }
                cur_pc = 0x80105CB4;
            }
            0x80105CB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105CBC => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 97 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80106358; return; }
                cur_pc = 0x80105CC8;
            }
            0x80105CC8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = if b_taken { 0x80105CE0 } else { 0x80105CD0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105cd0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105CD0 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801061F8; return; }
                cur_pc = 0x80105CD8;
            }
            0x80105CD8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105CE0 => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x801063D0; return; }
                cur_pc = 0x80105CEC;
            }
            0x80105CEC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105CF4 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 193 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80106DCC; return; }
                cur_pc = 0x80105D00;
            }
            0x80105D00 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x80105D3C } else { 0x80105D08 };
            }
            0x80105D08 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 161 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801066E0; return; }
                cur_pc = 0x80105D10;
            }
            0x80105D10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x80105D28 } else { 0x80105D18 };
            }
            0x80105D18 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8010654C; return; }
                cur_pc = 0x80105D20;
            }
            0x80105D20 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105D28 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0x00000914;
                if b_taken { p.cycles = cyc; p.pc = 0x8010686C; return; }
                cur_pc = 0x80105D34;
            }
            0x80105D34 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105D3C => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 225 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80107044; return; }
                cur_pc = 0x80105D48;
            }
            0x80105D48 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80105D50;
            }
            0x80105D50 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80106E24; return; }
                cur_pc = 0x80105D58;
            }
            0x80105D58 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80107374; return;
            }
            0x80105D60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x80105DA4 } else { 0x80105D70 };
            }
            0x80105D70 => {
                cyc += 5;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105D84;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80105D84 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80105DCC;
            }
            0x80105DA4 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[31] = 0x80105DB0;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80105DB0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x80105DCC;
            }
            0x80105DCC => {
                cyc += 13;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x0000000F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x80105E00;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D9C5C; return;
            }
            0x80105E00 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[5] = p.r[30] & 0xFF;
                let b_taken = p.r[5] != 0u32;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80105E20; return; }
                cur_pc = 0x80105E10;
            }
            0x80105E10 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80107374 } else { 0x80105E20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105e20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105E20 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80105E28;
            }
            0x80105E28 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[4] = 0x0000003D;
                cur_pc = if b_taken { 0x80105E3C } else { 0x80105E30 };
            }
            0x80105E30 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010736C; return;
            }
            0x80105E3C => {
                cyc += 2;
                p.r[31] = 0x80105E44;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105E44 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x80105E5C } else { 0x80105E4C };
            }
            0x80105E4C => {
                cyc += 2;
                p.r[31] = 0x80105E54;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105E54 => {
                cyc += 2;
                cur_pc = 0x80105E64;
            }
            0x80105E5C => {
                cyc += 2;
                p.r[31] = 0x80105E64;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80105E64 => {
                cyc += 2;
                p.r[31] = 0x80105E6C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80105E6C => {
                cyc += 2;
                p.r[31] = 0x80105E74;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80105E74 => {
                cyc += 2;
                p.r[4] = 0x0000003D;
                p.cycles = cyc; p.pc = 0x80107364; return;
            }
            0x80105E7C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.cycles = cyc; p.pc = 0x80107380; return;
            }
            0x80105E98 => {
                cyc += 6;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[16] = p.r[30] & 0xFF;
                p.r[5] = p.r[16];
                p.r[6] = p.r[8] << 16;
                p.r[31] = 0x80105EB0;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801075C8; return;
            }
            0x80105EB0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80107374; return; }
                cur_pc = 0x80105EB8;
            }
            0x80105EB8 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0x00000027;
                cur_pc = if b_taken { 0x80105ECC } else { 0x80105EC0 };
            }
            0x80105EC0 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80106814; return;
            }
            0x80105ECC => {
                cyc += 2;
                p.r[31] = 0x80105ED4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80105ED4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80105EEC } else { 0x80105EDC };
            }
            0x80105EDC => {
                cyc += 2;
                p.r[31] = 0x80105EE4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80105EE4 => {
                cyc += 2;
                cur_pc = 0x80105EF4;
            }
            0x80105EEC => {
                cyc += 2;
                p.r[31] = 0x80105EF4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80105EF4 => {
                cyc += 2;
                p.r[31] = 0x80105EFC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80105EFC => {
                cyc += 2;
                p.r[31] = 0x80105F04;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80105F04 => {
                cyc += 2;
                p.r[4] = 0x00000027;
                p.cycles = cyc; p.pc = 0x8010680C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105f0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80105F0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                cur_pc = if b_taken { 0x80105F50 } else { 0x80105F1C };
            }
            0x80105F1C => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105F30;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x80105F30 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                cur_pc = 0x80105F78;
            }
            0x80105F50 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80105F5C;
                p.r[6] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x80105F5C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                cur_pc = 0x80105F78;
            }
            0x80105F78 => {
                cyc += 18;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[20];
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[17];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80105FC0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80105FC0 => {
                cyc += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[21] = 0x00000006;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[8] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B10;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[16];
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010602C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800DA448; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

