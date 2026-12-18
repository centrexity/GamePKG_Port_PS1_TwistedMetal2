// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012CD50 {
        if v_pc < 0x8012C61C {
            if v_pc >= 0x8012C000 && v_pc <= 0x8012C0E0 { f_8012c000(p); return; }
            if v_pc >= 0x8012C0E8 && v_pc <= 0x8012C258 { f_8012c0e8(p); return; }
            if v_pc >= 0x8012C260 && v_pc <= 0x8012C420 { f_8012c260(p); return; }
            if v_pc >= 0x8012C428 && v_pc <= 0x8012C614 { f_8012c428(p); return; }
        } else {
            if v_pc >= 0x8012C61C && v_pc <= 0x8012C7AC { f_8012c61c(p); return; }
            if v_pc >= 0x8012C7B4 && v_pc <= 0x8012C928 { f_8012c7b4(p); return; }
            if v_pc >= 0x8012C934 && v_pc <= 0x8012CA6C { f_8012c934(p); return; }
            if v_pc >= 0x8012CA74 && v_pc <= 0x8012CBF8 { f_8012ca74(p); return; }
            if v_pc >= 0x8012CC04 && v_pc <= 0x8012CD48 { f_8012cc04(p); return; }
        }
    } else {
        if v_pc < 0x8012D7B4 {
            if v_pc >= 0x8012CD50 && v_pc <= 0x8012CFBC { f_8012cd50(p); return; }
            if v_pc >= 0x8012CFC0 && v_pc <= 0x8012D228 { f_8012cfc0(p); return; }
            if v_pc >= 0x8012D29C && v_pc <= 0x8012D474 { f_8012d29c(p); return; }
            if v_pc >= 0x8012D47C && v_pc <= 0x8012D600 { f_8012d47c(p); return; }
            if v_pc >= 0x8012D60C && v_pc <= 0x8012D7B0 { f_8012d60c(p); return; }
        } else {
            if v_pc >= 0x8012D7B4 && v_pc <= 0x8012D978 { f_8012d7b4(p); return; }
            if v_pc >= 0x8012D98C && v_pc <= 0x8012DB44 { f_8012d98c(p); return; }
            if v_pc >= 0x8012DB60 && v_pc <= 0x8012DD48 { f_8012db60(p); return; }
            if v_pc >= 0x8012DD64 && v_pc <= 0x8012DF34 { f_8012dd64(p); return; }
            if v_pc >= 0x8012DF3C && v_pc <= 0x8012DFF0 { f_8012df3c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8012c000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C000 => {
                cyc += 2;
                p.r[31] = 0x8012C008;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8012C008 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012C018 } else { 0x8012C014 };
            }
            0x8012C014 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x8012C018;
            }
            0x8012C018 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x8012C024 } else { 0x8012C020 };
            }
            0x8012C020 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8012C024;
            }
            0x8012C024 => {
                cyc += 2;
                p.r[31] = 0x8012C02C;
                p.cycles = cyc; p.pc = 0x800D1C24; return;
            }
            0x8012C02C => {
                cyc += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000026)) as u32;
                p.r[31] = 0x8012C038;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801206F4; return;
            }
            0x8012C038 => {
                cyc += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000027)) as u32;
                p.r[31] = 0x8012C044;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801206F4; return;
            }
            0x8012C044 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17]);
                p.r[31] = 0x8012C050;
                p.cycles = cyc; p.pc = 0x8011ED88; return;
            }
            0x8012C050 => {
                cyc += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[31] = 0x8012C05C;
                p.cycles = cyc; p.pc = 0x8011A268; return;
            }
            0x8012C05C => {
                cyc += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[31] = 0x8012C068;
                p.cycles = cyc; p.pc = 0x8011D5D0; return;
            }
            0x8012C068 => {
                cyc += 2;
                p.r[31] = 0x8012C070;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BAFC; return;
            }
            0x8012C070 => {
                cyc += 2;
                p.r[31] = 0x8012C078;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BD94; return;
            }
            0x8012C078 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0x00000001;
                cur_pc = if b_taken { 0x8012C0A0 } else { 0x8012C088 };
            }
            0x8012C088 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = 0x00000002;
                cur_pc = if b_taken { 0x8012C0A4 } else { 0x8012C098 };
            }
            0x8012C098 => {
                cyc += 2;
                p.r[31] = 0x8012C0A0;
                p.cycles = cyc; p.pc = 0x800D3850; return;
            }
            0x8012C0A0 => {
                cyc += 1;
                p.r[19] = 0x00000002;
                cur_pc = 0x8012C0A4;
            }
            0x8012C0A4 => {
                cyc += 2;
                p.r[21] = 0x0000009F;
                p.r[30] = 0x0000008C;
                cur_pc = 0x8012C0AC;
            }
            0x8012C0AC => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C868; return; }
                cur_pc = 0x8012C0B4;
            }
            0x8012C0B4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[31] = 0x8012C0C0;
                p.cycles = cyc; p.pc = 0x80128DB4; return;
            }
            0x8012C0C0 => {
                cyc += 2;
                p.r[31] = 0x8012C0C8;
                p.cycles = cyc; p.pc = 0x80112820; return;
            }
            0x8012C0C8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C0D4;
                p.cycles = cyc; p.pc = 0x801605B4; return;
            }
            0x8012C0D4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C0E0;
                p.cycles = cyc; p.pc = 0x8016016C; return;
            }
            0x8012C0E0 => {
                cyc += 2;
                p.r[31] = 0x8012C0E8;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c0e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C0E8 => {
                cyc += 2;
                p.r[31] = 0x8012C0F0;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012C0F0 => {
                cyc += 2;
                p.r[31] = 0x8012C0F8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012C0F8 => {
                cyc += 2;
                p.r[31] = 0x8012C100;
                p.cycles = cyc; p.pc = 0x800D1318; return;
            }
            0x8012C100 => {
                cyc += 12;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000018)) as u32;
                p.r[18] = p.r[2];
                p.r[5] = 0x00000002;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012C130;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012C130 => {
                cyc += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                p.r[7] = p.r[2];
                p.r[2] = ((p.r[3] as i32) >> 31) as u32;
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = if (p.r[20] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8012C164 } else { 0x8012C160 };
            }
            0x8012C160 => {
                cyc += 1;
                p.r[7] = 0x00000000;
                cur_pc = 0x8012C164;
            }
            0x8012C164 => {
                cyc += 6;
                p.r[5] = p.r[7] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[7]);
                p.r[31] = 0x8012C17C;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8012C17C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C188;
                p.cycles = cyc; p.pc = 0x801605B4; return;
            }
            0x8012C188 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C194;
                p.cycles = cyc; p.pc = 0x8016016C; return;
            }
            0x8012C194 => {
                cyc += 2;
                p.r[31] = 0x8012C19C;
                p.cycles = cyc; p.pc = 0x800D1858; return;
            }
            0x8012C19C => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = 0x00000073;
                p.r[6] = 0x00000019;
                p.r[31] = 0x8012C1B0;
                p.r[7] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x8012C1B0 => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000073;
                p.r[6] = 0x00000019;
                p.r[31] = 0x8012C1C4;
                p.r[7] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x8012C1C4 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000073;
                p.r[6] = 0x00000019;
                p.r[31] = 0x8012C1D8;
                p.r[7] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x8012C1D8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C7AC; return; }
                cur_pc = 0x8012C1EC;
            }
            0x8012C1EC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17]);
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFCA8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012C210 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C21C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C21C => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C228;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C228 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C0AC; return; }
                cur_pc = 0x8012C230;
            }
            0x8012C230 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C238 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012C258 } else { 0x8012C240 };
            }
            0x8012C240 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C2F8; return; }
                cur_pc = 0x8012C248;
            }
            0x8012C248 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C260; return; }
                cur_pc = 0x8012C250;
            }
            0x8012C250 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C2F8; return;
            }
            0x8012C258 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C848; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c260(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C260 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8012C2D8 } else { 0x8012C280 };
            }
            0x8012C280 => {
                cyc += 15;
                p.r[5] = 0x00000006;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF880;
                p.r[7] = 0x0000009F;
                p.r[2] = 0x00000050;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[31] = 0x8012C2BC;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C2BC => {
                cyc += 4;
                p.r[20] = 0x00000001;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C2CC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C2CC => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C2D8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C2D8 => {
                cyc += 2;
                p.r[31] = 0x8012C2E0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8012C2E0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000001F0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C79C; return; }
                cur_pc = 0x8012C2F0;
            }
            0x8012C2F0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C854; return;
            }
            0x8012C2F8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C4C8; return; }
                cur_pc = 0x8012C308;
            }
            0x8012C308 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0x0000000D;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012C348 } else { 0x8012C320 };
            }
            0x8012C320 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x8012C34C } else { 0x8012C330 };
            }
            0x8012C330 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012C34C } else { 0x8012C348 };
            }
            0x8012C348 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[22] as u8);
                cur_pc = 0x8012C34C;
            }
            0x8012C34C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8012C410 } else { 0x8012C35C };
            }
            0x8012C35C => {
                cyc += 21;
                p.r[5] = 0x00000002;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF88C;
                p.r[7] = 0x0000009F;
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF8BC;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF8EC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C3B0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C3B0 => {
                cyc += 3;
                p.r[4] = 0x00000078;
                p.r[31] = 0x8012C3BC;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C3BC => {
                cyc += 6;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8012C3D4;
                p.r[6] = 0x0000000D;
                p.cycles = cyc; p.pc = 0x8012CBC4; return;
            }
            0x8012C3D4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012C3E0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012CBF8; return;
            }
            0x8012C3E0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C3EC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C3EC => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C3F8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C3F8 => {
                cyc += 2;
                p.r[31] = 0x8012C400;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BAFC; return;
            }
            0x8012C400 => {
                cyc += 2;
                p.r[31] = 0x8012C408;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BD94; return;
            }
            0x8012C408 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C410 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C4A8; return; }
                cur_pc = 0x8012C420;
            }
            0x8012C420 => {
                cyc += 2;
                p.r[31] = 0x8012C428;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c428(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C428 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C434;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C434 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8012C448;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8012ACB8; return;
            }
            0x8012C448 => {
                cyc += 19;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000006;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF91C;
                p.r[7] = 0x0000009F;
                p.r[3] = 0x00000050;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF930;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C494;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C494 => {
                cyc += 3;
                p.r[4] = 0x0000012C;
                p.r[31] = 0x8012C4A0;
                p.r[5] = 0x00000258;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C4A0 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C4A8 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C4B4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C4B4 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C4C0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C4C0 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C4C8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C680; return; }
                cur_pc = 0x8012C4D8;
            }
            0x8012C4D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8012C5A4 } else { 0x8012C4E8 };
            }
            0x8012C4E8 => {
                cyc += 21;
                p.r[5] = 0x00000002;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF93C;
                p.r[7] = 0x0000009F;
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x0000001D), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF96C;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF99C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C53C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C53C => {
                cyc += 3;
                p.r[4] = 0x00000078;
                p.r[31] = 0x8012C548;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C548 => {
                cyc += 6;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8012C560;
                p.r[6] = 0x0000000E;
                p.cycles = cyc; p.pc = 0x8012CBC4; return;
            }
            0x8012C560 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012C56C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012CBF8; return;
            }
            0x8012C56C => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C578;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C578 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C584;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C584 => {
                cyc += 2;
                p.r[31] = 0x8012C58C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BAFC; return;
            }
            0x8012C58C => {
                cyc += 2;
                p.r[31] = 0x8012C594;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BD94; return;
            }
            0x8012C594 => {
                cyc += 2;
                p.r[31] = 0x8012C59C;
                p.cycles = cyc; p.pc = 0x800D3850; return;
            }
            0x8012C59C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C5A4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C61C; return; }
                cur_pc = 0x8012C5B4;
            }
            0x8012C5B4 => {
                cyc += 21;
                p.r[5] = 0x00000002;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF9C4;
                p.r[7] = 0x0000009F;
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x0000001E), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF9F8;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CFA28;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C608;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C608 => {
                cyc += 3;
                p.r[4] = 0x0000012C;
                p.r[31] = 0x8012C614;
                p.r[5] = 0x00000258;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C614 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c61c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C61C => {
                cyc += 20;
                p.r[5] = 0x00000006;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF91C;
                p.r[7] = 0x0000009F;
                p.r[2] = 0x00000050;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CFA54;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CFA80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C66C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C66C => {
                cyc += 3;
                p.r[4] = 0x0000012C;
                p.r[31] = 0x8012C678;
                p.r[5] = 0x00000258;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C678 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C848; return;
            }
            0x8012C680 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[20] = 0x00000001;
                p.r[31] = 0x8012C698;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8012ACB8; return;
            }
            0x8012C698 => {
                cyc += 19;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000006;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CF91C;
                p.r[7] = 0x0000009F;
                p.r[3] = 0x00000050;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF930;
                p.r[8] = 0x00000078;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C6E4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.cycles = cyc; p.pc = 0x8012B5FC; return;
            }
            0x8012C6E4 => {
                cyc += 3;
                p.r[4] = 0x0000012C;
                p.r[31] = 0x8012C6F0;
                p.r[5] = 0x00000258;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C6F0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012C6FC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C6FC => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012C858; return;
            }
            0x8012C704 => {
                cyc += 2;
                p.r[31] = 0x8012C70C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BD94; return;
            }
            0x8012C70C => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012C740 } else { 0x8012C714 };
            }
            0x8012C714 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012C72C } else { 0x8012C71C };
            }
            0x8012C71C => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[22];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8012C748 } else { 0x8012C724 };
            }
            0x8012C724 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C72C => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[18] == p.r[2];
                p.r[6] = p.r[23].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012C768 } else { 0x8012C738 };
            }
            0x8012C738 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C740 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012C848; return;
            }
            0x8012C748 => {
                cyc += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = p.r[23] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8].wrapping_add(0x00000001);
                p.w16(p.r[29].wrapping_add(0x00000040), p.r[7] as u16);
                p.r[7] = p.r[7] << 16;
                cur_pc = 0x8012C784;
            }
            0x8012C768 => {
                cyc += 7;
                p.r[23] = p.r[6];
                p.r[4] = p.r[17];
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.r[5] = 0x00000001;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8] << 16;
                cur_pc = 0x8012C784;
            }
            0x8012C784 => {
                cyc += 2;
                p.r[31] = 0x8012C78C;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8012B0EC; return;
            }
            0x8012C78C => {
                cyc += 3;
                p.r[4] = 0x00000078;
                p.r[31] = 0x8012C798;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C798 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8012C79C;
            }
            0x8012C79C => {
                cyc += 2;
                p.r[31] = 0x8012C7A4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C7A4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C7AC => {
                cyc += 2;
                p.r[31] = 0x8012C7B4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012BD94; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c7b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C7B4 => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8012C814 } else { 0x8012C7C0 };
            }
            0x8012C7C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012C7D8 } else { 0x8012C7C8 };
            }
            0x8012C7C8 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[19];
                cur_pc = if b_taken { 0x8012C7EC } else { 0x8012C7D0 };
            }
            0x8012C7D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C7D8 => {
                cyc += 3;
                p.r[2] = 0x00000004;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8012C7F4 } else { 0x8012C7E4 };
            }
            0x8012C7E4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C7EC => {
                cyc += 2;
                p.r[20] = 0x00000001;
                cur_pc = 0x8012C848;
            }
            0x8012C7F4 => {
                cyc += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[5] = 0x00000002;
                p.r[6] = p.r[23] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8].wrapping_add(0x00000001);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[7] as u16);
                p.r[7] = p.r[7] << 16;
                cur_pc = 0x8012C834;
            }
            0x8012C814 => {
                cyc += 8;
                p.r[6] = p.r[23].wrapping_add(0x00000001);
                p.r[23] = p.r[6];
                p.r[4] = p.r[17];
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[5] = 0x00000001;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8] << 16;
                cur_pc = 0x8012C834;
            }
            0x8012C834 => {
                cyc += 2;
                p.r[31] = 0x8012C83C;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8012B2D4; return;
            }
            0x8012C83C => {
                cyc += 3;
                p.r[4] = 0x00000078;
                p.r[31] = 0x8012C848;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012C848 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8012C854;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C854 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8012C858;
            }
            0x8012C858 => {
                cyc += 2;
                p.r[31] = 0x8012C860;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119834; return;
            }
            0x8012C860 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012C0AC; return;
            }
            0x8012C868 => {
                cyc += 2;
                p.r[31] = 0x8012C870;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012C870 => {
                cyc += 2;
                p.r[31] = 0x8012C878;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012C878 => {
                cyc += 2;
                p.r[31] = 0x8012C880;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012C880 => {
                cyc += 9;
                p.w8(p.r[17].wrapping_add(0x0000001E), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[31] = 0x8012C8A4;
                p.cycles = cyc; p.pc = 0x80128F3C; return;
            }
            0x8012C8A4 => {
                cyc += 14;
                p.r[2] = p.r[18];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000068));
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
            0x8012C8DC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFE8C0);
                p.w32(p.r[29].wrapping_add(0x00001738), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00001734), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00001730), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000172C), p.r[17]);
                p.r[31] = 0x8012C8F8;
                p.w32(p.r[29].wrapping_add(0x00001728), p.r[16]);
                p.cycles = cyc; p.pc = 0x80138784; return;
            }
            0x8012C8F8 => {
                cyc += 10;
                p.r[18] = p.r[29].wrapping_add(0x00000018);
                p.r[17] = p.r[29].wrapping_add(0x000000E4);
                p.r[16] = 0x00000042;
                p.r[19] = 0xFFFFFFFF;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CFB00;
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF618;
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[2]);
                cur_pc = 0x8012C920;
            }
            0x8012C920 => {
                cyc += 2;
                p.r[31] = 0x8012C928;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C928 => {
                cyc += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                if !b_taken { p.cycles = cyc; p.pc = 0x8012C934; return; }
                cur_pc = 0x8012C920;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c934(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012C934 => {
                cyc += 2;
                p.r[31] = 0x8012C93C;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C93C => {
                cyc += 2;
                p.r[31] = 0x8012C944;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C944 => {
                cyc += 2;
                p.r[31] = 0x8012C94C;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C94C => {
                cyc += 2;
                p.r[31] = 0x8012C954;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C954 => {
                cyc += 2;
                p.r[31] = 0x8012C95C;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C95C => {
                cyc += 2;
                p.r[31] = 0x8012C964;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C964 => {
                cyc += 2;
                p.r[31] = 0x8012C96C;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.cycles = cyc; p.pc = 0x8015E0D4; return;
            }
            0x8012C96C => {
                cyc += 5;
                p.r[16] = p.r[29].wrapping_add(0x000006B0);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[28].wrapping_add(0x000001F4), p.r[2]);
                p.r[31] = 0x8012C980;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015E8B0; return;
            }
            0x8012C980 => {
                cyc += 4;
                p.r[18] = p.r[29].wrapping_add(0x000006C0);
                p.r[17] = 0x00000022;
                p.r[19] = 0xFFFFFFFF;
                p.w32(p.r[28].wrapping_add(0x000001F8), p.r[16]);
                cur_pc = 0x8012C990;
            }
            0x8012C990 => {
                cyc += 2;
                p.r[31] = 0x8012C998;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8015F0B4; return;
            }
            0x8012C998 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[19];
                p.r[18] = p.r[18].wrapping_add(0x00000078);
                cur_pc = if b_taken { 0x8012C990 } else { 0x8012C9A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012C9A4 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017F1EC;
                p.r[3] = p.r[29].wrapping_add(0x000006C0);
                cur_pc = 0x8012C9B4;
            }
            0x8012C9B4 => {
                cyc += 6;
                p.w32(p.r[4], p.r[3]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                cur_pc = if b_taken { 0x8012C9B4 } else { 0x8012C9CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012C9CC => {
                cyc += 2;
                p.r[31] = 0x8012C9D4;
                p.cycles = cyc; p.pc = 0x80128B74; return;
            }
            0x8012C9D4 => {
                cyc += 9;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = 0x0000005B;
                p.r[2] = 0x00000070;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60388, p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 91 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x0000005B;
                cur_pc = if b_taken { 0x8012C9FC } else { 0x8012C9F8 };
            }
            0x8012C9F8 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x8012C9FC;
            }
            0x8012C9FC => {
                cyc += 7;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x8012CA1C } else { 0x8012CA18 };
            }
            0x8012CA18 => {
                cyc += 1;
                p.r[3] = 0x0000005B;
                cur_pc = 0x8012CA1C;
            }
            0x8012CA1C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[3] = 0x00000068;
                p.r[2] = if (p.r[4] as i32) < 104 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x00000068;
                cur_pc = if b_taken { 0x8012CA38 } else { 0x8012CA34 };
            }
            0x8012CA34 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x8012CA38;
            }
            0x8012CA38 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012CA50 } else { 0x8012CA4C };
            }
            0x8012CA4C => {
                cyc += 1;
                p.r[5] = 0x00000068;
                cur_pc = 0x8012CA50;
            }
            0x8012CA50 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012CA6C;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8012CA6C => {
                cyc += 2;
                p.r[31] = 0x8012CA74;
                p.cycles = cyc; p.pc = 0x80128C7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ca74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012CA74 => {
                cyc += 4;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[31] = 0x8012CA84;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8012A940; return;
            }
            0x8012CA84 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CFAAC;
                p.r[31] = 0x8012CA94;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x8012CA94 => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012CAAC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x8012CAAC => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012CAB8;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801291CC; return;
            }
            0x8012CAB8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012CB58 } else { 0x8012CAC0 };
            }
            0x8012CAC0 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CFAC0;
                p.r[31] = 0x8012CAD0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x8012CAD0 => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012CAE8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x8012CAE8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012CAF4;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801291CC; return;
            }
            0x8012CAF4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012CB58 } else { 0x8012CAFC };
            }
            0x8012CAFC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CFAD4;
                p.r[31] = 0x8012CB0C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x8012CB0C => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012CB24;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x8012CB24 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012CB30;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801291CC; return;
            }
            0x8012CB30 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8012CB58 } else { 0x8012CB38 };
            }
            0x8012CB38 => {
                cyc += 8;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012B82C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFAE8;
                p.r[6] = 0x00000095;
                p.r[31] = 0x8012CB58;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012B898; return;
            }
            0x8012CB58 => {
                cyc += 2;
                p.r[31] = 0x8012CB60;
                p.cycles = cyc; p.pc = 0x80136F0C; return;
            }
            0x8012CB60 => {
                cyc += 9;
                p.r[2] = 0x00000001;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00001738));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00001734));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00001730));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000172C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00001728));
                p.r[29] = p.r[29].wrapping_add(0x00001740);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CB84 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001D)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CB90 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CB9C => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CBAC => {
                cyc += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CBC4 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CBD4 => {
                cyc += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CBEC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000005)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CBF8 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000005), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cc04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012CC04 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CC10 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[2] = 0x0000000C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[19] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8012CC44 } else { 0x8012CC34 };
            }
            0x8012CC34 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000330)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012CCE8 } else { 0x8012CC44 };
            }
            0x8012CC44 => {
                cyc += 3;
                p.r[2] = 0x0000000D;
                let b_taken = p.r[19] != p.r[2];
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8012CC68 } else { 0x8012CC50 };
            }
            0x8012CC50 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000331)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012CC68 } else { 0x8012CC60 };
            }
            0x8012CC60 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8012CCE8;
            }
            0x8012CC68 => {
                cyc += 2;
                p.r[18] = 0x80160000;
                p.r[18] = 0x8016475C;
                cur_pc = 0x8012CC70;
            }
            0x8012CC70 => {
                cyc += 2;
                p.r[31] = 0x8012CC78;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x8012CC78 => {
                cyc += 4;
                p.r[16] = p.r[17] & 0xFF;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8012CCA8 } else { 0x8012CC88 };
            }
            0x8012CC88 => {
                cyc += 2;
                p.r[31] = 0x8012CC90;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013788C; return;
            }
            0x8012CC90 => {
                cyc += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012CC60 } else { 0x8012CCA0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CCA0 => {
                cyc += 2;
                cur_pc = 0x8012CC70;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CCA8 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x8012CCAC;
            }
            0x8012CCAC => {
                cyc += 2;
                p.r[31] = 0x8012CCB4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8013790C; return;
            }
            0x8012CCB4 => {
                cyc += 4;
                p.r[16] = p.r[17] & 0xFF;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8012CCE4 } else { 0x8012CCC4 };
            }
            0x8012CCC4 => {
                cyc += 2;
                p.r[31] = 0x8012CCCC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013783C; return;
            }
            0x8012CCCC => {
                cyc += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012CC60 } else { 0x8012CCDC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CCDC => {
                cyc += 2;
                cur_pc = 0x8012CCAC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CCE4 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8012CCE8;
            }
            0x8012CCE8 => {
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
            0x8012CD08 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x8012CD30;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.cycles = cyc; p.pc = 0x801377F0; return;
            }
            0x8012CD30 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x8012CD50; return; }
                cur_pc = 0x8012CD3C;
            }
            0x8012CD3C => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8012CD48;
                p.r[6] = 0x0000000E;
                p.cycles = cyc; p.pc = 0x80137854; return;
            }
            0x8012CD48 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012CDE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cd50(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012CD50 => {
                cyc += 6;
                p.r[17] = 0x00000000;
                p.r[19] = p.r8(p.r[28].wrapping_add(0x00000330)) as u32;
                p.r[18] = 0x4EC40000;
                p.r[18] = 0x4EC4EC4F;
                p.r[2] = 0x00000001;
                p.w8(p.r[28].wrapping_add(0x00000330), p.r[2] as u8);
                cur_pc = 0x8012CD68;
            }
            0x8012CD68 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8012CD78;
                p.cycles = cyc; p.pc = 0x8013790C; return;
            }
            0x8012CD78 => {
                cyc += 4;
                p.r[3] = p.r[17] & 0xFF;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8012CDE0 } else { 0x8012CD88 };
            }
            0x8012CD88 => {
                cyc += 2;
                p.r[31] = 0x8012CD90;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012CD90 => {
                cyc += 12;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[4] = ((p.r[7] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8012CDC0;
                p.r[4] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x8012CC10; return;
            }
            0x8012CDC0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x8012CD88 } else { 0x8012CDC8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CDC8 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8012CDD8;
                p.r[6] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x80137854; return;
            }
            0x8012CDD8 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8012CD68;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012CDE0 => {
                cyc += 1;
                p.w8(p.r[28].wrapping_add(0x00000330), p.r[19] as u8);
                cur_pc = 0x8012CDE4;
            }
            0x8012CDE4 => {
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
            0x8012CE04 => {
                cyc += 30;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x4EC40000;
                p.r[3] = 0x4EC4EC4F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[6] = p.r[6] & 0xFF;
                p.r[6] = p.r[6] << 9;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[5] = p.r[5] << 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4] << 1;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 2) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[3] = p.r[7] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 10;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & 0xFFFE;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CE7C => {
                cyc += 6;
                p.r[8] = p.r[5];
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r[4];
                p.r[4] = p.r[4] & 0x1;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012CF8C } else { 0x8012CE94 };
            }
            0x8012CE94 => {
                cyc += 11;
                p.r[3] = p.r[9] & 0xFFFF;
                p.r[2] = p.r[3] >> 1;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[8], p.r[2] as u16);
                p.r[2] = p.r16(p.r[8]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[2] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] >> 4;
                cur_pc = if b_taken { 0x8012CF2C } else { 0x8012CEC0 };
            }
            0x8012CEC0 => {
                cyc += 8;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r16(p.r[6]) as u32;
                                p.r[2] = if p.r[2] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] >> 9;
                cur_pc = if b_taken { 0x8012CF2C } else { 0x8012CEE0 };
            }
            0x8012CEE0 => {
                cyc += 10;
                p.r[2] = p.r[2] & 0x1;
                p.w8(p.r[7], p.r[2] as u8);
                p.r[2] = p.r[3] >> 8;
                p.r[2] = p.r[2] & 0x1;
                p.w8(p.r[5], p.r[2] as u8);
                p.r[2] = p.r8(p.r[7]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012CF1C } else { 0x8012CF08 };
            }
            0x8012CF08 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[8]) as u32;
                                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012CF8C } else { 0x8012CF1C };
            }
            0x8012CF1C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[5]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012CF34 } else { 0x8012CF2C };
            }
            0x8012CF2C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8012CF8C;
            }
            0x8012CF34 => {
                cyc += 22;
                p.r[5] = p.r16(p.r[6]) as u32;
                p.r[2] = p.r16(p.r[8]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_mult(p.r[5], p.r[2]);
                p.r[5] = p.lo;
                p.r[2] = 0x4EC40000;
                p.r[2] = 0x4EC4EC4F;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r[9] >> 10;
                p.r[2] = p.r[2] & 0xF;
                p.r[3] = ((p.r[5] as i32) >> 31) as u32;
                p.r[10] = p.hi;
                p.r[4] = ((p.r[10] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] ^ p.r[5];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x8012CF8C;
            }
            0x8012CF8C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012CF94 => {
                cyc += 6;
                p.r[3] = p.r[4];
                p.r[8] = 0x00000000;
                p.r[4] = p.r[6] & 0xFFFF;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8012CFF4; return; }
                cur_pc = 0x8012CFAC;
            }
            0x8012CFAC => {
                cyc += 1;
                p.r[5] = p.r[5] & 0xFFFF;
                cur_pc = 0x8012CFB0;
            }
            0x8012CFB0 => {
                cyc += 3;
                p.op_divu(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012CFC0; return; }
                cur_pc = 0x8012CFBC;
            }
            0x8012CFBC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012CFBC); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cfc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012CFC0 => {
                cyc += 13;
                p.r[3] = p.lo;
                p.r[2] = p.hi;
                                                p.op_mult(p.r[2], p.r[7]);
                p.r[10] = p.lo;
                                                p.op_mult(p.r[7], p.r[5]);
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                p.r[7] = p.lo;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[8].wrapping_add(p.r[10]);
                if b_taken { p.cycles = cyc; p.pc = 0x8012CFB0; return; }
                cur_pc = 0x8012CFF4;
            }
            0x8012CFF4 => {
                cyc += 4;
                p.r[2] = p.r[6] & 0xFFFF;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012D008 } else { 0x8012D004 };
            }
            0x8012D004 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012D004); return;
            }
            0x8012D008 => {
                cyc += 7;
                p.r[3] = p.hi;
                                                p.op_mult(p.r[3], p.r[7]);
                p.r[9] = p.lo;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8].wrapping_add(p.r[9]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D024 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D034;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8012D034 => {
                cyc += 4;
                p.r[16] = 0x00000000;
                p.r[4] = 0x0000000A;
                p.r[31] = 0x8012D044;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D044 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x8012D064 } else { 0x8012D050 };
            }
            0x8012D050 => {
                cyc += 2;
                p.r[31] = 0x8012D058;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D058 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x8012D06C } else { 0x8012D064 };
            }
            0x8012D064 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x8012D06C;
            }
            0x8012D06C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D080 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D09C;
                p.r[6] = p.r[6] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x8012D09C => {
                cyc += 18;
                p.r[8] = 0x00000000;
                p.r[7] = 0x00000005;
                p.r[9] = 0x00000004;
                p.r[6] = p.r[16].wrapping_add(0x0000000A);
                p.r[3] = p.r[16].wrapping_add(0x00000078);
                p.r[5] = 0x00000108;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D02EC;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w8(p.r[16].wrapping_add(0x00000048), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[16].wrapping_add(0x00000049), p.r[2] as u8);
                cur_pc = 0x8012D0E4;
            }
            0x8012D0E4 => {
                cyc += 18;
                p.r[2] = p.r[16].wrapping_add(p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000090), p.r[9] as u8);
                p.w16(p.r[3].wrapping_add(0x000000A0), 0u32 as u16);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x000000A3), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000094), p.r[8]);
                p.r[8] = p.r[8].wrapping_add(0x000000B8);
                p.w32(p.r[3].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000009C), 0u32);
                p.w16(p.r[6].wrapping_add(0x00000120), 0u32 as u16);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[7] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFC);
                cur_pc = if b_taken { 0x8012D0E4 } else { 0x8012D12C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012D12C => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D144 => {
                cyc += 16;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = 0xAAAA0000;
                p.r[2] = 0xAAAAAAAB;
                p.op_multu(p.r[5], p.r[2]);
                p.r[7] = p.hi;
                p.r[3] = p.r[7] >> 2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000120), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D184 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x8012D364; return; }
                cur_pc = 0x8012D1A8;
            }
            0x8012D1A8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012D1E8 } else { 0x8012D1B8 };
            }
            0x8012D1B8 => {
                cyc += 2;
                p.r[31] = 0x8012D1C0;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8012D1C0 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x8012D1D0;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x8012D1D0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D1E8;
                p.r[5] = p.r[16].wrapping_add(0x00000034);
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x8012D1E8 => {
                cyc += 5;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = 0x00000005;
                p.r[7] = 0x00000001;
                p.r[4] = p.r[16].wrapping_add(0x0000000A);
                p.r[3] = p.r[16].wrapping_add(0x00000078);
                cur_pc = 0x8012D1FC;
            }
            0x8012D1FC => {
                cyc += 11;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000120)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFE);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[3].wrapping_add(0x000000A4), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x000000A2), p.r[7] as u8);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                cur_pc = if b_taken { 0x8012D1FC } else { 0x8012D228 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012D228 => {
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
                p.r[31] = 0x8012D29C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d29c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012D29C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012D2BC } else { 0x8012D2AC };
            }
            0x8012D2AC => {
                cyc += 2;
                p.r[31] = 0x8012D2B4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x8012D2B4 => {
                cyc += 2;
                cur_pc = 0x8012D358;
            }
            0x8012D2BC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012D2E8 } else { 0x8012D2D4 };
            }
            0x8012D2D4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x8012D2E8;
            }
            0x8012D2E8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8012D340 } else { 0x8012D2F8 };
            }
            0x8012D2F8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8012D304;
                p.cycles = cyc; p.pc = 0x80138858; return;
            }
            0x8012D304 => {
                cyc += 4;
                p.r[5] = 0x00000008;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012D318 } else { 0x8012D314 };
            }
            0x8012D314 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012D314); return;
            }
            0x8012D318 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8012D330 } else { 0x8012D324 };
            }
            0x8012D324 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x8012D330 } else { 0x8012D32C };
            }
            0x8012D32C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012D32C); return;
            }
            0x8012D330 => {
                cyc += 4;
                p.r[5] = p.lo;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                cur_pc = 0x8012D350;
            }
            0x8012D340 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[5] = p.r[5] << 3;
                cur_pc = 0x8012D350;
            }
            0x8012D350 => {
                cyc += 2;
                p.r[31] = 0x8012D358;
                p.cycles = cyc; p.pc = 0x801566F8; return;
            }
            0x8012D358 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D364;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151378; return;
            }
            0x8012D364 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D37C => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D03AC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D037C;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D02DC;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[3]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8012D3D8;
                p.r[7] = p.r[6];
                p.cycles = cyc; p.pc = 0x80123DDC; return;
            }
            0x8012D3D8 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D3F0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x8012D420;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80123DDC; return;
            }
            0x8012D420 => {
                cyc += 14;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = 0x00000005;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[31] = 0x8012D458;
                p.r[5] = p.r[8].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x8012D458 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[19] = 0x00000000;
                p.r[18] = 0x00000000;
                p.r[31] = 0x8012D46C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x8012D46C => {
                cyc += 2;
                p.r[31] = 0x8012D474;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8012D474 => {
                cyc += 2;
                p.r[31] = 0x8012D47C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d47c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012D47C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012D820; return; }
                cur_pc = 0x8012D488;
            }
            0x8012D488 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000332)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x8012D824; return; }
                cur_pc = 0x8012D498;
            }
            0x8012D498 => {
                cyc += 2;
                p.r[31] = 0x8012D4A0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D4A0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000003;
                cur_pc = if b_taken { 0x8012D504 } else { 0x8012D4AC };
            }
            0x8012D4AC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012D56C } else { 0x8012D4C0 };
            }
            0x8012D4C0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D4EC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D4EC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D504 => {
                cyc += 2;
                p.r[31] = 0x8012D50C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D50C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8012D574 } else { 0x8012D518 };
            }
            0x8012D518 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012D56C } else { 0x8012D528 };
            }
            0x8012D528 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D554;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D554 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D56C => {
                cyc += 2;
                p.r[19] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012D7B0; return;
            }
            0x8012D574 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012D580;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D580 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8012D5A0 } else { 0x8012D58C };
            }
            0x8012D58C => {
                cyc += 2;
                p.r[31] = 0x8012D594;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D594 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012D5A4 } else { 0x8012D5A0 };
            }
            0x8012D5A0 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8012D5A4;
            }
            0x8012D5A4 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = 0x0000000D;
                cur_pc = if b_taken { 0x8012D5F4 } else { 0x8012D5AC };
            }
            0x8012D5AC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D5D8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D5D8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0x00000001;
                p.r[31] = 0x8012D5EC;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012D144; return;
            }
            0x8012D5EC => {
                cyc += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D5F4 => {
                cyc += 3;
                p.r[17] = 0x00000000;
                p.r[31] = 0x8012D600;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D600 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000B;
                p.cycles = cyc; p.pc = if b_taken { 0x8012D654 } else { 0x8012D60C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d60c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012D60C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D638;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D638 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0x00000001;
                p.r[31] = 0x8012D64C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012D144; return;
            }
            0x8012D64C => {
                cyc += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D654 => {
                cyc += 2;
                p.r[31] = 0x8012D65C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D65C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000A;
                cur_pc = if b_taken { 0x8012D6B0 } else { 0x8012D668 };
            }
            0x8012D668 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D694;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D694 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0x00000001;
                p.r[31] = 0x8012D6A8;
                p.r[6] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8012D144; return;
            }
            0x8012D6A8 => {
                cyc += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D6B0 => {
                cyc += 2;
                p.r[31] = 0x8012D6B8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D6B8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000C;
                cur_pc = if b_taken { 0x8012D70C } else { 0x8012D6C4 };
            }
            0x8012D6C4 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D6F0;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D6F0 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0x00000001;
                p.r[31] = 0x8012D704;
                p.r[6] = 0x00000003;
                p.cycles = cyc; p.pc = 0x8012D144; return;
            }
            0x8012D704 => {
                cyc += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D70C => {
                cyc += 2;
                p.r[31] = 0x8012D714;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D714 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x8012D768 } else { 0x8012D720 };
            }
            0x8012D720 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D74C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D74C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0x00000001;
                p.r[31] = 0x8012D760;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8012D144; return;
            }
            0x8012D760 => {
                cyc += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            0x8012D768 => {
                cyc += 2;
                p.r[31] = 0x8012D770;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012D770 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8012D7B4; return; }
                cur_pc = 0x8012D77C;
            }
            0x8012D77C => {
                cyc += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000002;
                p.r[2] = 0x00000005;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[31] = 0x8012D794;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x8012D794 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8012D7A0;
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x8012D7A0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000003;
                p.r[31] = 0x8012D7B0;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x8012D7B0 => {
                cyc += 1;
                p.r[2] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8012D7B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d7b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012D7B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFFFF;
                cur_pc = if b_taken { 0x8012D7F0 } else { 0x8012D7BC };
            }
            0x8012D7BC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = 0x00000005;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[31] = 0x8012D7D0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x8012D7D0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0x00000002;
                p.r[31] = 0x8012D7E0;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x8012D7E0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8012D7EC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122630; return;
            }
            0x8012D7EC => {
                cyc += 1;
                p.r[2] = p.r[18] & 0xFFFF;
                cur_pc = 0x8012D7F0;
            }
            0x8012D7F0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8012D814 } else { 0x8012D7F8 };
            }
            0x8012D7F8 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8012D80C } else { 0x8012D808 };
            }
            0x8012D808 => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x8012D80C;
            }
            0x8012D80C => {
                cyc += 2;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = 0x00000001;
                cur_pc = 0x8012D814;
            }
            0x8012D814 => {
                cyc += 3;
                p.w16(p.r[28].wrapping_add(0x00000332), p.r[2] as u16);
                cur_pc = 0x8012D824;
            }
            0x8012D820 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000332), 0u32 as u16);
                cur_pc = 0x8012D824;
            }
            0x8012D824 => {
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
            0x8012D844 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D860;
                p.r[6] = p.r[6] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x8012D860 => {
                cyc += 17;
                p.r[7] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[8] = 0x00000004;
                p.r[3] = p.r[16];
                p.r[5] = 0x00000090;
                p.r[4] = p.r[16];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D02CC;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = 0x00000010;
                p.w8(p.r[16].wrapping_add(0x00000048), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[16].wrapping_add(0x00000049), p.r[2] as u8);
                cur_pc = 0x8012D8A4;
            }
            0x8012D8A4 => {
                cyc += 17;
                p.r[2] = p.r[16].wrapping_add(p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000090), p.r[8] as u8);
                p.w16(p.r[3].wrapping_add(0x000000A0), 0u32 as u16);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x000000A3), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000094), p.r[7]);
                p.r[7] = p.r[7].wrapping_add(0x00000040);
                p.w32(p.r[3].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000009C), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000018);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8012D8A4 } else { 0x8012D8E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012D8E8 => {
                cyc += 8;
                p.r[2] = 0x00000008;
                p.w8(p.r[16].wrapping_add(0x00000210), p.r[2] as u8);
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012D908 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x8012DAF8; return; }
                cur_pc = 0x8012D92C;
            }
            0x8012D92C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8012D970 } else { 0x8012D93C };
            }
            0x8012D93C => {
                cyc += 2;
                p.r[31] = 0x8012D944;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8012D944 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x8012D954;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x8012D954 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D96C;
                p.r[5] = p.r[16].wrapping_add(0x00000034);
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x8012D96C => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8012D970;
            }
            0x8012D970 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                p.r[3] = p.r[16];
                cur_pc = 0x8012D978;
            }
            0x8012D978 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000210)) as u32;
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8012D9A4 } else { 0x8012D98C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d98c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012D98C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000A4), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x000000A2), p.r[5] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x8012D9B0;
            }
            0x8012D9A4 => {
                cyc += 3;
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x8012D9B0;
            }
            0x8012D9B0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x8012D978; return; }
                cur_pc = 0x8012D9BC;
            }
            0x8012D9BC => {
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
                p.r[31] = 0x8012DA30;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8012DA30 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012DA50 } else { 0x8012DA40 };
            }
            0x8012DA40 => {
                cyc += 2;
                p.r[31] = 0x8012DA48;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x8012DA48 => {
                cyc += 2;
                cur_pc = 0x8012DAEC;
            }
            0x8012DA50 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8012DA7C } else { 0x8012DA68 };
            }
            0x8012DA68 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x8012DA7C;
            }
            0x8012DA7C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8012DAD4 } else { 0x8012DA8C };
            }
            0x8012DA8C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8012DA98;
                p.cycles = cyc; p.pc = 0x80138858; return;
            }
            0x8012DA98 => {
                cyc += 4;
                p.r[5] = 0x00000008;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012DAAC } else { 0x8012DAA8 };
            }
            0x8012DAA8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012DAA8); return;
            }
            0x8012DAAC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8012DAC4 } else { 0x8012DAB8 };
            }
            0x8012DAB8 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x8012DAC4 } else { 0x8012DAC0 };
            }
            0x8012DAC0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8012DAC0); return;
            }
            0x8012DAC4 => {
                cyc += 4;
                p.r[5] = p.lo;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                cur_pc = 0x8012DAE4;
            }
            0x8012DAD4 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[5] = p.r[5] << 3;
                cur_pc = 0x8012DAE4;
            }
            0x8012DAE4 => {
                cyc += 2;
                p.r[31] = 0x8012DAEC;
                p.cycles = cyc; p.pc = 0x801566F8; return;
            }
            0x8012DAEC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012DAF8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151378; return;
            }
            0x8012DAF8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DB10 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[7];
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8012DB30;
                p.r[17] = p.r[4];
                p.cycles = cyc; p.pc = 0x80123828; return;
            }
            0x8012DB30 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[3] = p.r[17];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D029C;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x8012DB44;
            }
            0x8012DB44 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.w8(p.r[3].wrapping_add(0x0000001C), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                if !b_taken { p.cycles = cyc; p.pc = 0x8012DB60; return; }
                cur_pc = 0x8012DB44;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012db60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012DB60 => {
                cyc += 13;
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[17].wrapping_add(0x00000030), p.r[2] as u8);
                p.r[2] = 0x0000003C;
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[2] = p.r[17];
                p.w32(p.r[2].wrapping_add(0x00000034), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DB94 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x00000018;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x8012DBC0;
            }
            0x8012DBC0 => {
                cyc += 9;
                p.r[16] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] != p.r[20];
                cur_pc = if b_taken { 0x8012DC0C } else { 0x8012DBE4 };
            }
            0x8012DBE4 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                cur_pc = 0x8012DC10;
            }
            0x8012DC0C => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                cur_pc = 0x8012DC10;
            }
            0x8012DC10 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8012DC48 } else { 0x8012DC24 };
            }
            0x8012DC24 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[31] = 0x8012DC30;
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x8012DC30 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[18].wrapping_add(0x00000011);
                p.r[31] = 0x8012DC40;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x801226FC; return;
            }
            0x8012DC40 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000030), p.r[18] as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                cur_pc = 0x8012DC48;
            }
            0x8012DC48 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x8012DBC0 } else { 0x8012DC58 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012DC58 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8012DC80 } else { 0x8012DC68 };
            }
            0x8012DC68 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x8012DC6C;
            }
            0x8012DC6C => {
                cyc += 5;
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x8012DC6C } else { 0x8012DC80 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012DC80 => {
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
            0x8012DCA4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012DCB8;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80123430; return;
            }
            0x8012DCB8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8012DCDC } else { 0x8012DCC8 };
            }
            0x8012DCC8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x8012DCDC;
            }
            0x8012DCDC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x8012DCF8 } else { 0x8012DCEC };
            }
            0x8012DCEC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012DCF8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8012DB94; return;
            }
            0x8012DCF8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DD0C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8012DD28;
                p.cycles = cyc; p.pc = 0x8012AEC4; return;
            }
            0x8012DD28 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DD38 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CFD9C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DD48 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8012DD64;
                p.cycles = cyc; p.pc = 0x8012ACB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012dd64(p: &mut Psx) {
    match p.pc {
            0x8012DD64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8012DD74 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF60);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFDB0;
                p.r[6] = 0x00000053;
                p.r[7] = 0x00000001;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012D024;
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                p.r[31] = 0x8012DDAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012B898; return;
            }
            0x8012DDAC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CFDC8;
                p.r[31] = 0x8012DDBC;
                p.r[5] = 0x00000000;
                p.pc = 0x80121C64; return;
            }
            0x8012DDBC => {
                p.cycles += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012DDD4;
                p.r[7] = 0x00000000;
                p.pc = 0x80121C8C; return;
            }
            0x8012DDD4 => {
                p.cycles += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[17] = 0x000000F0;
                p.r[31] = 0x8012DDF0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143E64; return;
            }
            0x8012DDF0 => {
                p.cycles += 2;
                p.r[31] = 0x8012DDF8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80141BA0; return;
            }
            0x8012DDF8 => {
                p.cycles += 7;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x8012DE14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143DA4; return;
            }
            0x8012DE14 => {
                p.cycles += 2;
                p.r[31] = 0x8012DE1C;
                p.r[4] = p.r[16];
                p.pc = 0x80141AA4; return;
            }
            0x8012DE1C => {
                p.cycles += 8;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012DF84;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x000000A0);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8012DE3C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012DE58;
                p.r[5] = 0x00000000;
                p.pc = 0x8012DE7C; return;
            }
            0x8012DE58 => {
                p.cycles += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012DE64;
                p.r[5] = 0x00000000;
                p.pc = 0x8012DD74; return;
            }
            0x8012DE64 => {
                p.cycles += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8012DE7C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[31] = 0x8012DE9C;
                p.r[5] = 0x8016475C;
                p.pc = 0x80137954; return;
            }
            0x8012DE9C => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012DEA8;
                p.r[5] = 0x00000000;
                p.pc = 0x80137948; return;
            }
            0x8012DEA8 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000338));
                p.r[31] = 0x8012DEB4;
                p.r[4] = p.r[16];
                p.pc = 0x80137814; return;
            }
            0x8012DEB4 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012DEC0;
                p.r[5] = 0x00000001;
                p.pc = 0x80137930; return;
            }
            0x8012DEC0 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012DECC;
                p.r[5] = 0x00000001;
                p.pc = 0x80137900; return;
            }
            0x8012DECC => {
                p.cycles += 2;
                p.r[31] = 0x8012DED4;
                p.pc = 0x80138888; return;
            }
            0x8012DED4 => {
                p.cycles += 15;
                p.r[3] = 0x4EC40000;
                p.r[3] = 0x4EC4EC4F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[6] = p.r[3] << 1;
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[6] = p.r[6] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[31] = 0x8012DF10;
                p.r[6] = p.r[2].wrapping_sub(p.r[6]);
                p.pc = 0x801378A4; return;
            }
            0x8012DF10 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012DF1C;
                p.r[5] = 0x00000004;
                p.pc = 0x80137918; return;
            }
            0x8012DF1C => {
                p.cycles += 2;
                p.r[31] = 0x8012DF24;
                p.r[4] = p.r[16];
                p.pc = 0x80137864; return;
            }
            0x8012DF24 => {
                p.cycles += 2;
                p.r[31] = 0x8012DF2C;
                p.pc = 0x8012CD08; return;
            }
            0x8012DF2C => {
                p.cycles += 2;
                p.r[31] = 0x8012DF34;
                p.r[4] = 0x00000000;
                p.pc = 0x801414CC; return;
            }
            0x8012DF34 => {
                p.cycles += 2;
                p.r[31] = 0x8012DF3C;
                p.r[4] = 0x00000000;
                p.pc = 0x8014510C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012df3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012DF3C => {
                cyc += 2;
                p.r[31] = 0x8012DF44;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8012BE5C; return;
            }
            0x8012DF44 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012DF50;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80137954; return;
            }
            0x8012DF50 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000338));
                                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012DF68 } else { 0x8012DF64 };
            }
            0x8012DF64 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8012DF68;
            }
            0x8012DF68 => {
                cyc += 7;
                p.w32(p.r[28].wrapping_add(0x00000338), p.r[2]);
                p.r[2] = 0x00000000;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012DF84 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFC80);
                p.r[4] = 0x0000001B;
                p.w32(p.r[29].wrapping_add(0x0000037C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000378), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000374), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000370), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000036C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000368), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000364), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000360), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000035C), p.r[17]);
                p.r[31] = 0x8012DFB8;
                p.w32(p.r[29].wrapping_add(0x00000358), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x8012DFB8 => {
                cyc += 2;
                p.r[31] = 0x8012DFC0;
                p.r[16] = 0x0000000F;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x8012DFC0 => {
                cyc += 2;
                p.r[31] = 0x8012DFC8;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            0x8012DFC8 => {
                cyc += 10;
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x00000000;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[31] = 0x8012DFF0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x8012DFF0 => {
                cyc += 8;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8012E010;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

