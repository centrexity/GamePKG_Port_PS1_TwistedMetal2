// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FB1EC {
        if v_pc >= 0x800FA074 && v_pc <= 0x800FA2B4 { f_800fa074(p); return; }
        if v_pc >= 0x800FA2BC && v_pc <= 0x800FA550 { f_800fa2bc(p); return; }
        if v_pc >= 0x800FA5BC && v_pc <= 0x800FA880 { f_800fa5bc(p); return; }
        if v_pc >= 0x800FA8C4 && v_pc <= 0x800FABB8 { f_800fa8c4(p); return; }
        if v_pc >= 0x800FABD4 && v_pc <= 0x800FAED8 { f_800fabd4(p); return; }
        if v_pc >= 0x800FAEE4 && v_pc <= 0x800FB194 { f_800faee4(p); return; }
    } else {
        if v_pc >= 0x800FB1EC && v_pc <= 0x800FB470 { f_800fb1ec(p); return; }
        if v_pc >= 0x800FB4D4 && v_pc <= 0x800FB768 { f_800fb4d4(p); return; }
        if v_pc >= 0x800FB7C8 && v_pc <= 0x800FBA64 { f_800fb7c8(p); return; }
        if v_pc >= 0x800FBAE0 && v_pc <= 0x800FBCF4 { f_800fbae0(p); return; }
        if v_pc >= 0x800FBD04 && v_pc <= 0x800FBF5C { f_800fbd04(p); return; }
        if v_pc >= 0x800FBFA8 && v_pc <= 0x800FBFA8 { f_800fbfa8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fa074(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FA074 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA080;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA080 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800FA090;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA090 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800FA0A0;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA0A0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA42C; return; }
                cur_pc = 0x800FA0B8;
            }
            0x800FA0B8 => {
                cyc += 12;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA3DC; return; }
                cur_pc = 0x800FA0E8;
            }
            0x800FA0E8 => {
                cyc += 11;
                p.r[18] = 0x80180000;
                p.r[18] = 0x801829F0;
                p.r[22] = 0x0000002F;
                p.r[17] = p.r[5];
                p.r[16] = p.r[17];
                p.r[30] = p.r[16];
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                cur_pc = 0x800FA114;
            }
            0x800FA114 => {
                cyc += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA368; return; }
                cur_pc = 0x800FA13C;
            }
            0x800FA13C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800FA190 } else { 0x800FA154 };
            }
            0x800FA154 => {
                cyc += 15;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0x0000008C;
                p.r[11] = 0x0000000A;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                cur_pc = 0x800FA19C;
            }
            0x800FA190 => {
                cyc += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800FA19C;
            }
            0x800FA19C => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800FA1C8 } else { 0x800FA1B4 };
            }
            0x800FA1B4 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800FA1CC } else { 0x800FA1BC };
            }
            0x800FA1BC => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800FA1C8;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800FA1C8 => {
                cyc += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = 0x800FA1CC;
            }
            0x800FA1CC => {
                cyc += 10;
                p.r[2] = 0x00000120;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x00000030);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA1F4;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA1F4 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800FA20C;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA20C => {
                cyc += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                cur_pc = if b_taken { 0x800FA260 } else { 0x800FA22C };
            }
            0x800FA22C => {
                cyc += 13;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0x0000008C;
                p.r[11] = 0x0000000A;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                cur_pc = 0x800FA284;
            }
            0x800FA260 => {
                cyc += 9;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800FA284;
            }
            0x800FA284 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800FA2B0 } else { 0x800FA29C };
            }
            0x800FA29C => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FA2B4 } else { 0x800FA2A4 };
            }
            0x800FA2A4 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800FA2B0;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800FA2B0 => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = 0x800FA2B4;
            }
            0x800FA2B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = if b_taken { 0x800FA2FC } else { 0x800FA2BC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa2bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FA2BC => {
                cyc += 16;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182C84;
                p.r[5] = 0x80182C70;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = 0x80182F10;
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x00000114;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                cur_pc = 0x800FA344;
            }
            0x800FA2FC => {
                cyc += 18;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80182C70;
                p.r[5] = p.r[17].wrapping_add(p.r[3]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = 0x80182F10;
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[8] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = 0x00000110;
                p.r[3] = 0x80182C84;
                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[22] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                cur_pc = 0x800FA344;
            }
            0x800FA344 => {
                cyc += 2;
                p.r[31] = 0x800FA34C;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800FA34C => {
                cyc += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80182E00;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800FA368;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA368 => {
                cyc += 29;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[22] = p.r[22].wrapping_add(0x00000008);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.r[3] = p.r[19] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[12]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[11] = p.r[11].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[11]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[12] = p.r[12].wrapping_add(0x00000008);
                p.r[11] = p.r[11].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[11]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x00000014);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000014);
                if b_taken { p.cycles = cyc; p.pc = 0x800FA114; return; }
                cur_pc = 0x800FA3DC;
            }
            0x800FA3DC => {
                cyc += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182E78;
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[31] = 0x800FA410;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA410 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA41C;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA41C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x800FA670; return;
            }
            0x800FA42C => {
                cyc += 14;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[21] = ((p.r[2] as i32) >> 24) as u32;
                p.r[22] = p.r[21] << 1;
                p.r[2] = p.r[22].wrapping_add(p.r[12]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[17] = p.r[21] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA67C; return; }
                cur_pc = 0x800FA464;
            }
            0x800FA464 => {
                cyc += 22;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = 0x80180000;
                p.r[18] = 0x80182B30;
                p.r[17] = p.r[17].wrapping_add(p.r[21]);
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[2] = 0x0000011B;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x0000004C;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA4BC;
                p.r[17] = p.r[17] << 3;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA4BC => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800FA4D8;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA4D8 => {
                cyc += 19;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                p.r[17] = p.r[17].wrapping_add(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = 0x0000008C;
                p.r[3] = 0x0000000A;
                p.r[18] = p.r[18].wrapping_add(0x00000154);
                p.r[17] = p.r[17].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800FA544 } else { 0x800FA524 };
            }
            0x800FA524 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FA548 } else { 0x800FA52C };
            }
            0x800FA52C => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800FA538;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800FA538 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800FA544;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800FA544 => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = 0x800FA548;
            }
            0x800FA548 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA5BC; return; }
                cur_pc = 0x800FA550;
            }
            0x800FA550 => {
                cyc += 27;
                p.r[4] = p.r[20];
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = 0x80182C70;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.r[6] = 0x80182F10;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[2] = 0x00000114;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800FA62C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa5bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FA5BC => {
                cyc += 28;
                p.r[4] = p.r[20];
                p.r[9] = 0x80180000;
                p.r[9] = 0x80182C70;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = 0x80182F10;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[3].wrapping_add(p.r[9]);
                p.r[2] = 0x00000110;
                p.r[10] = 0x0000004B;
                p.r[9] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                cur_pc = 0x800FA62C;
            }
            0x800FA62C => {
                cyc += 2;
                p.r[31] = 0x800FA634;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800FA634 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182E00;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r[21] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                cur_pc = 0x800FA670;
            }
            0x800FA670 => {
                cyc += 2;
                p.r[31] = 0x800FA678;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA678 => {
                cyc += 1;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x800FA67C;
            }
            0x800FA67C => {
                cyc += 13;
                                p.r[4] = p.r32(p.r[12].wrapping_add(0x000001F0));
                p.r[3] = p.r16(p.r[12].wrapping_add(0x00000186)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800FA6B4 } else { 0x800FA6B0 };
            }
            0x800FA6B0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FA6B0); return;
            }
            0x800FA6B4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FA6CC } else { 0x800FA6C0 };
            }
            0x800FA6C0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FA6CC } else { 0x800FA6C8 };
            }
            0x800FA6C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FA6C8); return;
            }
            0x800FA6CC => {
                cyc += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800FA6D8;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800FA6D8 => {
                cyc += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 71 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FA724 } else { 0x800FA714 };
            }
            0x800FA714 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000046;
                cur_pc = if b_taken { 0x800FA728 } else { 0x800FA71C };
            }
            0x800FA71C => {
                cyc += 2;
                p.r[3] = p.r[20];
                cur_pc = 0x800FA728;
            }
            0x800FA724 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800FA728;
            }
            0x800FA728 => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                p.r[2] = p.r[19] << 4;
                cur_pc = if b_taken { 0x800FA7D8 } else { 0x800FA734 };
            }
            0x800FA734 => {
                cyc += 38;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80182914;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = 0x000000EF;
                p.r[3] = 0x00000012;
                p.r[4] = 0x00000135;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = 0x0000001C;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x0000291C)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r16(p.r[1].wrapping_add(0x0000292C)) as u32;
                p.r[4] = p.r[8];
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[6] = p.r[6].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002924), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002934), p.r[6] as u16);
                p.r[31] = 0x800FA7CC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800FA7CC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA7D8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA7D8 => {
                cyc += 25;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182938;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.r[6] = 0x000000EE;
                p.r[2] = 0x00000011;
                p.r[3] = 0x00000136;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x0000001D;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800FA83C;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA83C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800FA84C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA84C => {
                cyc += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000670);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[2] = 0x0000000B;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA870;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA870 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000684);
                p.r[31] = 0x800FA880;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA880 => {
                cyc += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[12].wrapping_add(0x000007FA)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = if b_taken { 0x800FA8F8 } else { 0x800FA8C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa8c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FA8C4 => {
                cyc += 13;
                p.r[5] = p.r[17].wrapping_add(p.r[16]);
                p.r[5] = p.r[5].wrapping_add(0x000006A4);
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x00000026;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = 0x00000059;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800FA930;
            }
            0x800FA8F8 => {
                cyc += 14;
                p.r[5] = p.r[17].wrapping_add(0x00000690);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0x00000022;
                p.r[8] = 0x00000059;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x00000026;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                cur_pc = 0x800FA930;
            }
            0x800FA930 => {
                cyc += 2;
                p.r[31] = 0x800FA938;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800FA938 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182FF0;
                p.r[31] = 0x800FA968;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA968 => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0x00000075;
                cur_pc = if b_taken { 0x800FA9CC } else { 0x800FA970 };
            }
            0x800FA970 => {
                cyc += 23;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80183EE8;
                p.r[3] = 0x00000140;
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBC, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBC, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBD, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBD, 16, p.r[2] as u16);
                p.r[2] = 0x0000007B;
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBE, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBE, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBF, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBF, 16, p.r[2] as u16);
                p.r[31] = 0x800FA9CC;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FA9CC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA9D8;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800FA9D8 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FAA0C => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF38);
                p.r[8] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[16]);
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[8] as u16);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                if b_taken { p.cycles = cyc; p.pc = 0x800FB07C; return; }
                cur_pc = 0x800FAA48;
            }
            0x800FAA48 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800FB07C; return; }
                cur_pc = 0x800FAA5C;
            }
            0x800FAA5C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FB07C; return; }
                cur_pc = 0x800FAA70;
            }
            0x800FAA70 => {
                cyc += 2;
                p.r[31] = 0x800FAA78;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FAA78 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x800FB054; return; }
                cur_pc = 0x800FAA80;
            }
            0x800FAA80 => {
                cyc += 2;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[8] as u16);
                p.cycles = cyc; p.pc = 0x800FB054; return;
            }
            0x800FAA88 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FAAA0;
                p.r[6] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FAAA0 => {
                cyc += 17;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[22] = p.r[8] << 16;
                p.r[4] = ((p.r[22] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000029EC), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800FABD4; return; }
                cur_pc = 0x800FAAE4;
            }
            0x800FAAE4 => {
                cyc += 2;
                p.r[20] = 0x00000000;
                p.r[19] = 0x00000000;
                cur_pc = 0x800FAAEC;
            }
            0x800FAAEC => {
                cyc += 39;
                p.r[2] = ((p.r[22] as i32) >> 16) as u32;
                p.r[16] = p.r[2] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = 0x801829F0;
                p.r[2] = p.r[16].wrapping_add(p.r[8]);
                p.r[17] = p.r[2].wrapping_add(p.r[19]);
                p.r[3] = p.r[21] << 3;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[18] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x00000004;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18]) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FAB88;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            0x800FAB88 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FAB94;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FAB94 => {
                cyc += 9;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182AB8;
                p.r[4] = p.r[16].wrapping_add(p.r[8]);
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FABB8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FABB8 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                if !b_taken { p.cycles = cyc; p.pc = 0x800FABD4; return; }
                cur_pc = 0x800FAAEC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fabd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FABD4 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FABEC;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FABEC => {
                cyc += 47;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[8] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[19] = p.r[18] << 4;
                p.r[16] = p.r[19].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182FA8;
                p.r[17] = p.r[16].wrapping_add(p.r[8]);
                p.r[2] = 0x00000004;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001B)) as u32;
                p.r[5] = 0x00000000;
                p.r[3] = 0x00000024;
                p.r[4] = p.r[17];
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0x000000DD;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x000000C8;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0x00000096;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[31] = 0x800FACA8;
                p.r[21] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            0x800FACA8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FACB4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FACB4 => {
                cyc += 9;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182FA8;
                p.r[17] = 0x80182FBC;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r[16].wrapping_add(p.r[17]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FACD8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FACD8 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000024));
                p.r[6] = 0x0000000A;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182F10;
                p.r[31] = 0x800FACF8;
                p.r[5] = p.r[16].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FACF8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800FAE4C } else { 0x800FAD10 };
            }
            0x800FAD10 => {
                cyc += 4;
                p.r[20] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[19]);
                p.r[30] = 0x00000000;
                p.r[23] = 0x00000000;
                cur_pc = 0x800FAD20;
            }
            0x800FAD20 => {
                cyc += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[22] = 0x00000000;
                p.r[19] = p.r[23];
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[23]);
                p.r[2] = p.r[8].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[17] = p.r[2] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182C70;
                p.r[2] = p.r[17].wrapping_add(p.r[8]);
                p.r[16] = p.r[2].wrapping_add(p.r[23]);
                cur_pc = 0x800FAD5C;
            }
            0x800FAD5C => {
                cyc += 28;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000004;
                p.r[6] = p.r[19].wrapping_add(p.r[17]);
                p.r[3] = p.r[8].wrapping_add(p.r[17]);
                p.r[3] = p.r[18].wrapping_add(p.r[3]);
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182C70;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00002F16)) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00002C7E), p.r[2] as u16);
                p.r[6] = 0x00000024;
                p.r[2] = 0x00000096;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[6] as u8);
                p.r[31] = 0x800FADCC;
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FADCC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800FADD8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            0x800FADD8 => {
                cyc += 3;
                p.r[2] = if (p.r[22] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x800FAD5C } else { 0x800FADE4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FADE4 => {
                cyc += 18;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[4] = 0x80180000;
                p.r[4] = 0x80182E00;
                p.r[5] = 0x00000000;
                p.r[16] = p.r[8].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00002F14)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(p.r[30]);
                p.r[31] = 0x800FAE2C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FAE2C => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x0000000C);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000028);
                cur_pc = if b_taken { 0x800FAD20 } else { 0x800FAE4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FAE4C => {
                cyc += 15;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[21] = 0x00000000;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80182FC8;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[18] = p.r[2] << 2;
                p.r[17] = p.r[18].wrapping_add(p.r[19]);
                p.r[16] = p.r[18];
                cur_pc = 0x800FAE88;
            }
            0x800FAE88 => {
                cyc += 20;
                p.r[6] = p.r[16].wrapping_add(p.r[19]);
                p.r[2] = 0x00000004;
                p.w8(p.r[6].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[6].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00002F16)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000001;
                p.r[3] = 0x00000024;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002FD6), p.r[2] as u16);
                p.r[2] = 0x00000096;
                p.w8(p.r[6].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[6].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[6].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[31] = 0x800FAED8;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FAED8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FAEE4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800faee4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FAEE4 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = if (p.r[21] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                if b_taken { p.cycles = cyc; p.pc = 0x800FAE88; return; }
                cur_pc = 0x800FAEF4;
            }
            0x800FAEF4 => {
                cyc += 21;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182FF0;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00002F14)) as u32;
                p.r[4] = p.r[16].wrapping_add(p.r[17]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FAF48;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FAF48 => {
                cyc += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000028));
                p.r[21] = 0x00000000;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FAF64;
                p.r[6] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FAF64 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029EC), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC08);
                cur_pc = if b_taken { 0x800FB054 } else { 0x800FAF7C };
            }
            0x800FAF7C => {
                cyc += 4;
                p.r[23] = p.r[17].wrapping_add(0xFFFFFB40);
                p.r[22] = p.r[16].wrapping_add(p.r[2]);
                p.r[20] = p.r[16];
                p.r[19] = 0x00000000;
                cur_pc = 0x800FAF8C;
            }
            0x800FAF8C => {
                cyc += 34;
                p.r[2] = p.r[16].wrapping_add(p.r[23]);
                p.r[17] = p.r[2].wrapping_add(p.r[19]);
                p.r[3] = p.r[21] << 3;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[18] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x00000004;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18]) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[17];
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[5] = 0x00000000;
                p.r[3] = p.r[20].wrapping_add(p.r[23]);
                p.r[20] = p.r[20].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0x00000080;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FB014;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            0x800FB014 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FB020;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB020 => {
                cyc += 6;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[22];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FB038;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FB038 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[22].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x800FAF8C } else { 0x800FB054 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FB054 => {
                cyc += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800FAA88; return; }
                cur_pc = 0x800FB074;
            }
            0x800FB074 => {
                cyc += 2;
                p.r[31] = 0x800FB07C;
                p.cycles = cyc; p.pc = 0x800FB0B0; return;
            }
            0x800FB07C => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[29] = p.r[29].wrapping_add(0x000000C8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FB0B0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800FB0E0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FB0E0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0x00000005;
                cur_pc = if b_taken { 0x800FB12C } else { 0x800FB0E8 };
            }
            0x800FB0E8 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80183EE8;
                p.r[31] = 0x800FB0F8;
                p.cycles = cyc; p.pc = 0x80144CF4; return;
            }
            0x800FB0F8 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60FBB, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60FBB, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60FBB, 16, 0u32 as u8);
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x60FBB] >> 24) & 0xFF;
                                p.r[2] = p.r[2] & 0xFD;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60FBB, 24, p.r[2] as u8);
                p.r[22] = 0x00000005;
                cur_pc = 0x800FB12C;
            }
            0x800FB12C => {
                cyc += 10;
                p.r[20] = 0x0000000A;
                p.r[30] = 0x0000010E;
                p.r[23] = 0x0000013E;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80182914;
                p.r[8] = 0x80182EA8;
                p.r[21] = 0x80182914;
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                cur_pc = 0x800FB154;
            }
            0x800FB154 => {
                cyc += 8;
                p.r[4] = p.r[21];
                p.r[5] = 0x00000001;
                p.r[8] = 0x00000008;
                p.w8(p.r[21].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0x00000038;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB174;
                p.r[16] = p.r[19].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB174 => {
                cyc += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0x00000028;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB194;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB194 => {
                cyc += 22;
                p.r[4] = p.r[19].wrapping_add(0x0000003C);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[3] = 0x00000009;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[8] = 0x000000D6;
                p.r[2] = 0x00000051;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[8] = 0x000000E2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB1EC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb1ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FB1EC => {
                cyc += 9;
                p.r[4] = p.r[19].wrapping_add(0x00000048);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000001;
                p.r[8] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0x00000038;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB210;
                p.r[16] = p.r[19].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB210 => {
                cyc += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0x00000028;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB230;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB230 => {
                cyc += 10;
                p.r[4] = p.r[19].wrapping_add(0x00000084);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB258;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FB258 => {
                cyc += 9;
                p.r[16] = p.r[19].wrapping_add(0xFFFFFFDC);
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0x00000028;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB27C;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB27C => {
                cyc += 22;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFFF4);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[3] = 0x00000054;
                p.r[2] = 0x00000013;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[8] = 0x000000D6;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x00000022;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB2D4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FB2D4 => {
                cyc += 9;
                p.r[4] = p.r[19].wrapping_add(0x00000090);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000001;
                p.r[8] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0x00000038;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB2F8;
                p.r[16] = p.r[19].wrapping_add(0x000000B4);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB2F8 => {
                cyc += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0x00000028;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB318;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB318 => {
                cyc += 20;
                p.r[4] = p.r[19].wrapping_add(0x000000CC);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000095;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x0000009C;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB368;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FB368 => {
                cyc += 13;
                p.r[2] = p.r[19].wrapping_add(0x00000564);
                p.r[16] = p.r[18].wrapping_add(p.r[2]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0x00000028;
                p.r[2] = p.r[19].wrapping_add(0x0000057C);
                p.r[17] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[22] as u8);
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB39C;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB39C => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.r[31] = 0x800FB3A8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB3A8 => {
                cyc += 16;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000064;
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000015;
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0x00000011;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000026;
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[22] as u8);
                p.r[31] = 0x800FB3E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FB3E8 => {
                cyc += 2;
                p.r[31] = 0x800FB3F0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FB3F0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000111;
                cur_pc = if b_taken { 0x800FB45C } else { 0x800FB3F8 };
            }
            0x800FB3F8 => {
                cyc += 23;
                p.r[2] = 0x000000A0;
                p.r[3] = 0x0000013B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[8] = 0x000000E2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[2] = 0x0000009D;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x000000E5;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800FB454;
                p.cycles = cyc; p.pc = 0x800FB8AC; return;
            }
            0x800FB454 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FB528; return;
            }
            0x800FB45C => {
                cyc += 2;
                p.r[31] = 0x800FB464;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FB464 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x00000111;
                if b_taken { p.cycles = cyc; p.pc = 0x800FB4D4; return; }
                cur_pc = 0x800FB470;
            }
            0x800FB470 => {
                cyc += 25;
                p.r[4] = 0x00000071;
                p.r[2] = 0x000000A0;
                p.r[3] = 0x0000009B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[8] = 0x000000E2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[4] = 0x0000006E;
                p.r[2] = 0x0000009D;
                p.r[3] = 0x0000009E;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x000000E5;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800FB524; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb4d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FB4D4 => {
                cyc += 20;
                p.r[2] = 0x0000002D;
                p.r[3] = 0x0000013B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x0000006F;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x00000072;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[23] as u16);
                cur_pc = 0x800FB524;
            }
            0x800FB524 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                cur_pc = 0x800FB528;
            }
            0x800FB528 => {
                cyc += 11;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[8] = p.r[8].wrapping_add(0x0000076C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[21] = p.r[21].wrapping_add(0x0000076C);
                p.r[18] = p.r[18].wrapping_add(0x0000076C);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                if b_taken { p.cycles = cyc; p.pc = 0x800FB154; return; }
                cur_pc = 0x800FB554;
            }
            0x800FB554 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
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
            0x800FB588 => {
                cyc += 12;
                p.r[6] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180A74;
                p.r[7] = p.r[6] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                p.w32(p.r[4], p.r[3]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FB5D8 } else { 0x800FB5B8 };
            }
            0x800FB5B8 => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180A7C;
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] ^ 0x1;
                p.w32(p.r[3], p.r[2]);
                p.w32(p.r[4], 0u32);
                cur_pc = 0x800FB5D8;
            }
            0x800FB5D8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180A7C;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                cur_pc = if b_taken { 0x800FB640 } else { 0x800FB5F4 };
            }
            0x800FB5F4 => {
                cyc += 19;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801829F0;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x0000008C;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[3] as u8);
                p.r[3] = 0x0000000A;
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                cur_pc = 0x800FB67C;
            }
            0x800FB640 => {
                cyc += 15;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801829F0;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800FB67C;
            }
            0x800FB67C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FB684 => {
                cyc += 9;
                p.r[6] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180A7C;
                p.r[3] = p.r[6] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                cur_pc = if b_taken { 0x800FB70C } else { 0x800FB6A8 };
            }
            0x800FB6A8 => {
                cyc += 25;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80182C70;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.r[6] = 0x0000008C;
                p.r[5] = 0x0000000A;
                p.r[4] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[5] as u8);
                cur_pc = 0x800FB760;
            }
            0x800FB70C => {
                cyc += 21;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80182C70;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.r[4] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800FB760;
            }
            0x800FB760 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FB768 => {
                cyc += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[8] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180AC8;
                p.r[2] = p.op_lwl(0x80180ACB, p.r[2]);
                p.r[2] = p.op_lwr(0x80180AC8, p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x00000023), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[7] = 0x66660000;
                p.r[7] = 0x66666667;
                p.r[4] = p.r[29].wrapping_add(0x00000022);
                p.r[6] = p.r[29].wrapping_add(0x00000022);
                p.r[5] = p.r[29].wrapping_add(0x0000001F);
                p.op_mult(p.r[8], p.r[7]);
                p.cycles = cyc; p.pc = 0x800FB7C8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb7c8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FB7C8 => {
                cyc += 11;
                p.r[2] = ((p.r[8] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 2) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[2];
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                let b_taken = p.r[4] == p.r[6];
                p.r[8] = p.r[3];
                cur_pc = if b_taken { 0x800FB804 } else { 0x800FB7F4 };
            }
            0x800FB7F4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FB804 } else { 0x800FB7FC };
            }
            0x800FB7FC => {
                cyc += 2;
                let b_taken = p.r[8] == 0u32;
                cur_pc = if b_taken { 0x800FB80C } else { 0x800FB804 };
            }
            0x800FB804 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w8(p.r[4], p.r[2] as u8);
                cur_pc = 0x800FB80C;
            }
            0x800FB80C => {
                cyc += 3;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[5];
                p.op_mult(p.r[8], p.r[7]);
                cur_pc = if b_taken { 0x800FB7C8 } else { 0x800FB818 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FB818 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = 0x00000024;
                p.r[6] = 0x00000096;
                p.r[31] = 0x800FB82C;
                p.r[7] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800FB82C => {
                cyc += 9;
                p.r[4] = 0x00000004;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r[16];
                p.r[6] = p.r[17];
                p.r[2] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800FB850;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.cycles = cyc; p.pc = 0x801139D8; return;
            }
            0x800FB850 => {
                cyc += 2;
                p.r[31] = 0x800FB858;
                p.r[4] = 0x00000004;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x800FB858 => {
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
            0x800FB878 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800FB888;
                p.cycles = cyc; p.pc = 0x8011E1C4; return;
            }
            0x800FB888 => {
                cyc += 9;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162830;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FB8AC => {
                cyc += 46;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80182FFC;
                p.r[4] = 0x80182FFC;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0x00000005;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x00000028;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x000000D1;
                p.r[2] = 0x00000012;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x0000013A;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60BFF, 24, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C00, 24, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C01, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C01, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C02, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C02, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C03, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C03, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C04, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C04, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C00, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C00, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C00, 16, 0u32 as u8);
                p.r[31] = 0x800FB964;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB964 => {
                cyc += 33;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[17] = 0x00000032;
                p.r[2] = 0x00000034;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C05, 24, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C06, 24, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C07, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C07, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C08, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C08, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C09, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C09, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0A, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0A, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C06, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C06, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C06, 16, 0u32 as u8);
                p.r[31] = 0x800FB9E8;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FB9E8 => {
                cyc += 31;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = 0x000000D3;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C0B, 24, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C0C, 24, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0D, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0D, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0E, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0E, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0F, 0, p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C0F, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C10, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C10, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C0C, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C0C, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C0C, 16, 0u32 as u8);
                p.r[31] = 0x800FBA64;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FBA64 => {
                cyc += 31;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000138;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C11, 24, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C12, 24, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C13, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C13, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C14, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C14, 16, p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C15, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C15, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C16, 0, p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60C16, 16, p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C12, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C12, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60C12, 16, 0u32 as u8);
                p.r[31] = 0x800FBAE0;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fbae0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FBAE0 => {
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
            0x800FBB0C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80182FFC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800FBB30;
                p.r[5] = 0x80182FFC;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FBB30 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FBB3C;
                p.r[5] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FBB3C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FBB48;
                p.r[5] = p.r[16].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FBB48 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FBB54;
                p.r[5] = p.r[16].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FBB54 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBB6C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800FBB7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBB7C => {
                cyc += 9;
                p.r[16] = 0x00000032;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC0, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC2, p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC4, p.r[16]);
                p.r[31] = 0x800FBBA0;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBBA0 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC1, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC3, p.r[16]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBBC4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80183F08;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.ram[0x60FC2];
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000032;
                cur_pc = if b_taken { 0x800FBC20 } else { 0x800FBBEC };
            }
            0x800FBBEC => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC0, p.r[4]);
                p.w32(p.r[3], p.r[5]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC4, p.r[16]);
                p.r[31] = 0x800FBC08;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBC08 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC1, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC3, p.r[16]);
                cur_pc = 0x800FBC30;
            }
            0x800FBC20 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC1, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC3, p.r[5]);
                cur_pc = 0x800FBC30;
            }
            0x800FBC30 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBC44 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800FBC54;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBC54 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000064;
                cur_pc = if b_taken { 0x800FBC7C } else { 0x800FBC5C };
            }
            0x800FBC5C => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC0, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC2, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC4, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC1, 0u32);
                cur_pc = 0x800FBC7C;
            }
            0x800FBC7C => {
                cyc += 7;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80183F10;
                p.r[2] = p.ram[0x60FC4];
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) > 0;
                p.w32_ram(0x60FC4, p.r[2]);
                cur_pc = if b_taken { 0x800FBCF4 } else { 0x800FBC98 };
            }
            0x800FBC98 => {
                cyc += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC1];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60FC3];
                p.r[3] = 0x00000064;
                p.w32(p.r[5], p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC0, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC2, p.r[4]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FBCE4 } else { 0x800FBCC8 };
            }
            0x800FBCC8 => {
                cyc += 2;
                p.r[31] = 0x800FBCD0;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBCD0 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC0, p.r[2]);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC2, p.r[2]);
                cur_pc = 0x800FBCE4;
            }
            0x800FBCE4 => {
                cyc += 2;
                p.r[31] = 0x800FBCEC;
                p.cycles = cyc; p.pc = 0x8011E16C; return;
            }
            0x800FBCEC => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC1, p.r[2]);
                cur_pc = 0x800FBCF4;
            }
            0x800FBCF4 => {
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

pub fn f_800fbd04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FBD04 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FBD54 } else { 0x800FBD10 };
            }
            0x800FBD10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FBD28 } else { 0x800FBD18 };
            }
            0x800FBD18 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = 0x000000FF;
                cur_pc = if b_taken { 0x800FBD3C } else { 0x800FBD20 };
            }
            0x800FBD20 => {
                cyc += 2;
                p.r[8] = 0x00000000;
                cur_pc = 0x800FBD88;
            }
            0x800FBD28 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[8] = 0x000000BA;
                cur_pc = if b_taken { 0x800FBD70 } else { 0x800FBD34 };
            }
            0x800FBD34 => {
                cyc += 2;
                p.r[8] = 0x00000000;
                cur_pc = 0x800FBD88;
            }
            0x800FBD3C => {
                cyc += 6;
                p.r[7] = 0x00000000;
                p.r[4] = 0x00000000;
                p.r[6] = 0x000000FF;
                p.r[3] = 0x00000000;
                p.r[2] = 0x00000000;
                cur_pc = 0x800FBD9C;
            }
            0x800FBD54 => {
                cyc += 7;
                p.r[8] = 0x000000FF;
                p.r[7] = 0x0000002A;
                p.r[4] = 0x00000000;
                p.r[6] = 0x000000FF;
                p.r[3] = 0x00000073;
                p.r[2] = 0x00000000;
                cur_pc = 0x800FBD9C;
            }
            0x800FBD70 => {
                cyc += 6;
                p.r[7] = 0x0000009B;
                p.r[4] = 0x00000020;
                p.r[6] = 0x000000DD;
                p.r[3] = 0x000000E7;
                p.r[2] = 0x00000032;
                cur_pc = 0x800FBD9C;
            }
            0x800FBD88 => {
                cyc += 5;
                p.r[7] = 0x00000070;
                p.r[4] = 0x0000000A;
                p.r[6] = 0x00000031;
                p.r[3] = 0x00000094;
                p.r[2] = 0x00000029;
                cur_pc = 0x800FBD9C;
            }
            0x800FBD9C => {
                cyc += 14;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[7] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[8] as u8);
                p.w8(p.r[5].wrapping_add(0x00000015), p.r[7] as u8);
                p.w8(p.r[5].wrapping_add(0x00000016), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000C), p.r[6] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000E), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001C), p.r[6] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001D), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001E), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBDD4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 13 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FBDE8 } else { 0x800FBDE0 };
            }
            0x800FBDE0 => {
                cyc += 2;
                p.r[2] = 0x00000003;
                cur_pc = 0x800FBDF4;
            }
            0x800FBDE8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (0u32 as i32) < (p.r[4] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FBDF4 } else { 0x800FBDF0 };
            }
            0x800FBDF0 => {
                cyc += 1;
                p.r[2] = 0x00000002;
                cur_pc = 0x800FBDF4;
            }
            0x800FBDF4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBDFC => {
                cyc += 27;
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00003B28), 0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00003B34), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x801837C8;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x0000035E), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x0000035F), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x0000035D), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00003B24), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FBE68 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x800FBE94;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D1A20; return;
            }
            0x800FBE94 => {
                cyc += 11;
                p.r[19] = p.r[20] << 3;
                p.r[2] = p.r[19].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[21] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B24)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                if b_taken { p.cycles = cyc; p.pc = 0x800FC024; return; }
                cur_pc = 0x800FBEC0;
            }
            0x800FBEC0 => {
                cyc += 18;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182308;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000004;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000080;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FBF08;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FBF08 => {
                cyc += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000025;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x0000000C;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EAA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EAB)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FBF5C;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FBF5C => {
                cyc += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EA8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EA9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EAC)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FBFA8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fbfa8(p: &mut Psx) {
    match p.pc {
            0x800FBFA8 => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EAE)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[4] = 0x00FF0000;
                p.r[4] = 0x00FFFFFF;
                p.r[5] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r[16] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[18], p.r[2]);
                p.r[3] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[18]);
                p.r[17] = p.r[17] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[17];
                p.w32(p.r[18], p.r[2]);
                p.pc = 0x800FC024; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

