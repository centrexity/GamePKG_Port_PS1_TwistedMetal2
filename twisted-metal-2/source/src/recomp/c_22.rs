// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F9084 {
        if v_pc >= 0x800F8004 && v_pc <= 0x800F8294 { f_800f8004(p); return; }
        if v_pc >= 0x800F82A0 && v_pc <= 0x800F84AC { f_800f82a0(p); return; }
        if v_pc >= 0x800F84E4 && v_pc <= 0x800F8758 { f_800f84e4(p); return; }
        if v_pc >= 0x800F87D4 && v_pc <= 0x800F8A8C { f_800f87d4(p); return; }
        if v_pc >= 0x800F8A90 && v_pc <= 0x800F8D2C { f_800f8a90(p); return; }
        if v_pc >= 0x800F8D98 && v_pc <= 0x800F9050 { f_800f8d98(p); return; }
    } else {
        if v_pc >= 0x800F9084 && v_pc <= 0x800F92B8 { f_800f9084(p); return; }
        if v_pc >= 0x800F9334 && v_pc <= 0x800F95EC { f_800f9334(p); return; }
        if v_pc >= 0x800F95F0 && v_pc <= 0x800F988C { f_800f95f0(p); return; }
        if v_pc >= 0x800F98F8 && v_pc <= 0x800F9BBC { f_800f98f8(p); return; }
        if v_pc >= 0x800F9C00 && v_pc <= 0x800F9ED4 { f_800f9c00(p); return; }
        if v_pc >= 0x800F9ED8 && v_pc <= 0x800F9FF8 { f_800f9ed8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f8004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F8004 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x800F8028 } else { 0x800F8014 };
            }
            0x800F8014 => {
                cyc += 3;
                p.r[5] = p.r[16];
                p.r[31] = 0x800F8020;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011566C; return;
            }
            0x800F8020 => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[20] = 0x00000003;
                cur_pc = 0x800F8028;
            }
            0x800F8028 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F81AC } else { 0x800F8038 };
            }
            0x800F8038 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F8180 } else { 0x800F8054 };
            }
            0x800F8054 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x800F8124 } else { 0x800F806C };
            }
            0x800F806C => {
                cyc += 11;
                p.r[17] = p.r[19] << 1;
                p.r[2] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[21] = (p.r16(p.r[1].wrapping_add(0x00001DF2)) as i16 as i32) as u32;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800F811C } else { 0x800F8098 };
            }
            0x800F8098 => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = 0x800F809C;
            }
            0x800F809C => {
                cyc += 19;
                p.r[18] = p.r[2] << 3;
                p.r[2] = p.r[16] << 1;
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DF2;
                p.r[3] = p.r[18].wrapping_add(p.r[7]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[30];
                cur_pc = if b_taken { 0x800F8100 } else { 0x800F80E8 };
            }
            0x800F80E8 => {
                cyc += 3;
                p.r[21] = p.r[3];
                p.r[31] = 0x800F80F4;
                p.r[20] = p.r[30];
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800F80F4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F811C } else { 0x800F8100 };
            }
            0x800F8100 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800F809C } else { 0x800F811C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F811C => {
                cyc += 2;
                p.r[19] = p.r[21];
                p.r[2] = p.r[21] << 1;
                cur_pc = 0x800F8124;
            }
            0x800F8124 => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[23], p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[23].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                                p.w32(p.r[23].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x800F833C; return; }
                cur_pc = 0x800F8178;
            }
            0x800F8178 => {
                cyc += 2;
                p.r[20] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800F8338; return;
            }
            0x800F8180 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000020));
                                p.w32(p.r[23], p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000024));
                                p.w32(p.r[23].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[20] = 0xFFFFFFFF;
                p.w32(p.r[23].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800F833C; return;
            }
            0x800F81AC => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                cur_pc = if b_taken { 0x800F8218 } else { 0x800F81D0 };
            }
            0x800F81D0 => {
                cyc += 18;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[23], p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[23].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.cycles = cyc; p.pc = 0x800F8330; return;
            }
            0x800F8218 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22].wrapping_add(0x00000050);
                if b_taken { p.cycles = cyc; p.pc = 0x800F82EC; return; }
                cur_pc = 0x800F8234;
            }
            0x800F8234 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F82EC; return; }
                cur_pc = 0x800F8250;
            }
            0x800F8250 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F826C } else { 0x800F8268 };
            }
            0x800F8268 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F826C;
            }
            0x800F826C => {
                cyc += 10;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000B8));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[5] = p.r[2] << 6;
                if b_taken { p.cycles = cyc; p.pc = 0x800F82A0; return; }
                cur_pc = 0x800F8294;
            }
            0x800F8294 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000B8));
                p.cycles = cyc; p.pc = 0x800F82B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f82a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F82A0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800F82B0;
            }
            0x800F82B0 => {
                cyc += 3;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F82C0 } else { 0x800F82BC };
            }
            0x800F82BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F82BC); return;
            }
            0x800F82C0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F82D8 } else { 0x800F82CC };
            }
            0x800F82CC => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x800F82D8 } else { 0x800F82D4 };
            }
            0x800F82D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F82D4); return;
            }
            0x800F82D8 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r[22].wrapping_add(0x00000050);
                cur_pc = 0x800F82EC;
            }
            0x800F82EC => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F82F8;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F82F8 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[23], p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[23].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800F8330;
            }
            0x800F8330 => {
                cyc += 2;
                p.w32(p.r[23].wrapping_add(0x00000008), p.r[2]);
                p.r[20] = 0xFFFFFFFF;
                cur_pc = 0x800F8338;
            }
            0x800F8338 => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x800F833C;
            }
            0x800F833C => {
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
            0x800F8370 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801828D0;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000538), p.r[4]);
                p.r[31] = 0x800F83C4;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800F83C4 => {
                cyc += 2;
                p.r[31] = 0x800F83CC;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F83CC => {
                cyc += 2;
                p.r[31] = 0x800F83D4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x800FBC44; return;
            }
            0x800F83D4 => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000024;
                p.r[6] = 0x00000096;
                p.r[31] = 0x800F83E8;
                p.r[7] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800F83E8 => {
                cyc += 19;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FC0];
                p.r[4] = 0x00000002;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181E34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016286C;
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[3]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x00000093;
                p.r[6] = 0x0000001E;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80181E28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x800F8434;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x80113A14; return;
            }
            0x800F8434 => {
                cyc += 2;
                p.r[31] = 0x800F843C;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x800F843C => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x801828F0;
                p.r[31] = 0x800F846C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F846C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800F847C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F847C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F84A0 } else { 0x800F8494 };
            }
            0x800F8494 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F84A0;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FBE68; return;
            }
            0x800F84A0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F84AC;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FD0D0; return;
            }
            0x800F84AC => {
                cyc += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[4] = p.r32(p.r[11].wrapping_add(0x000001F0));
                p.r[3] = p.r16(p.r[11].wrapping_add(0x00000186)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F84E8 } else { 0x800F84E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f84e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F84E4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F84E4); return;
            }
            0x800F84E8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F8500 } else { 0x800F84F4 };
            }
            0x800F84F4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F8500 } else { 0x800F84FC };
            }
            0x800F84FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F84FC); return;
            }
            0x800F8500 => {
                cyc += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800F850C;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800F850C => {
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
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 71 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F8558 } else { 0x800F8548 };
            }
            0x800F8548 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000046;
                cur_pc = if b_taken { 0x800F855C } else { 0x800F8550 };
            }
            0x800F8550 => {
                cyc += 2;
                p.r[3] = p.r[20];
                cur_pc = 0x800F855C;
            }
            0x800F8558 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F855C;
            }
            0x800F855C => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                p.r[2] = 0x000000D7;
                cur_pc = if b_taken { 0x800F862C } else { 0x800F8568 };
            }
            0x800F8568 => {
                cyc += 38;
                p.r[18] = 0x80180000;
                p.r[18] = 0x80182914;
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = p.r[16].wrapping_add(p.r[18]);
                p.r[4] = 0x0000000A;
                p.r[3] = 0x00000050;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0x000000E1;
                p.w16(p.r[17].wrapping_add(0x00000018), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000001A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000291C)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x0000292C)) as u32;
                p.r[4] = p.r[8];
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002924), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002934), p.r[3] as u16);
                p.r[31] = 0x800F8600;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800F8600 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F860C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F860C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x00000024);
                p.r[31] = 0x800F861C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F861C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = p.r[18].wrapping_add(0x0000003C);
                p.r[31] = 0x800F862C;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F862C => {
                cyc += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F8664;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800F8664 => {
                cyc += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F86B0 } else { 0x800F86A0 };
            }
            0x800F86A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x0000002E;
                cur_pc = if b_taken { 0x800F86B4 } else { 0x800F86A8 };
            }
            0x800F86A8 => {
                cyc += 2;
                p.r[3] = p.r[20];
                cur_pc = 0x800F86B4;
            }
            0x800F86B0 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F86B4;
            }
            0x800F86B4 => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F887C; return; }
                cur_pc = 0x800F86C0;
            }
            0x800F86C0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                cur_pc = if b_taken { 0x800F8758 } else { 0x800F86D8 };
            }
            0x800F86D8 => {
                cyc += 32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x0000010F;
                p.r[4] = 0x00000096;
                p.r[5] = 0x0000013D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x0000009B;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000010E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000095;
                p.r[4] = 0x0000013E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x0000009C;
                p.cycles = cyc; p.pc = 0x800F87D4; return;
            }
            0x800F8758 => {
                cyc += 31;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x0000010F;
                p.r[4] = 0x000000B2;
                p.r[5] = 0x0000013D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x000000B7;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000010E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x000000B1;
                p.r[4] = 0x0000013E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x000000B8;
                p.cycles = cyc; p.pc = 0x800F87D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f87d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F87D4 => {
                cyc += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8];
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = 0x801829A4;
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800F8850;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800F8850 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F885C;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F885C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800F886C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F886C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800F887C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F887C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x800F8C08; return; }
                cur_pc = 0x800F8894;
            }
            0x800F8894 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F8BB8; return; }
                cur_pc = 0x800F88C4;
            }
            0x800F88C4 => {
                cyc += 11;
                p.r[18] = 0x80180000;
                p.r[18] = 0x801829F0;
                p.r[22] = 0x000000A2;
                p.r[17] = p.r[5];
                p.r[16] = p.r[17];
                p.r[30] = p.r[16];
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                cur_pc = 0x800F88F0;
            }
            0x800F88F0 => {
                cyc += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F8B44; return; }
                cur_pc = 0x800F8918;
            }
            0x800F8918 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800F896C } else { 0x800F8930 };
            }
            0x800F8930 => {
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
                cur_pc = 0x800F8978;
            }
            0x800F896C => {
                cyc += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800F8978;
            }
            0x800F8978 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F89A4 } else { 0x800F8990 };
            }
            0x800F8990 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800F89A8 } else { 0x800F8998 };
            }
            0x800F8998 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F89A4;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800F89A4 => {
                cyc += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = 0x800F89A8;
            }
            0x800F89A8 => {
                cyc += 10;
                p.r[2] = 0x00000120;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x000000A3);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F89D0;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F89D0 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F89E8;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F89E8 => {
                cyc += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                cur_pc = if b_taken { 0x800F8A3C } else { 0x800F8A08 };
            }
            0x800F8A08 => {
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
                cur_pc = 0x800F8A60;
            }
            0x800F8A3C => {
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
                cur_pc = 0x800F8A60;
            }
            0x800F8A60 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F8A8C } else { 0x800F8A78 };
            }
            0x800F8A78 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F8A90; return; }
                cur_pc = 0x800F8A80;
            }
            0x800F8A80 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F8A8C;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800F8A8C => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F8A90; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8a90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F8A90 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x800F8AD8 } else { 0x800F8A98 };
            }
            0x800F8A98 => {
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
                cur_pc = 0x800F8B20;
            }
            0x800F8AD8 => {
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
                cur_pc = 0x800F8B20;
            }
            0x800F8B20 => {
                cyc += 2;
                p.r[31] = 0x800F8B28;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F8B28 => {
                cyc += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80182E00;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F8B44;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8B44 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F88F0; return; }
                cur_pc = 0x800F8BB8;
            }
            0x800F8BB8 => {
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
                p.r[31] = 0x800F8BEC;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8BEC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F8BF8;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8BF8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x800F8E4C; return;
            }
            0x800F8C08 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F8E54; return; }
                cur_pc = 0x800F8C40;
            }
            0x800F8C40 => {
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
                p.r[2] = 0x000000BF;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F8C98;
                p.r[17] = p.r[17] << 3;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8C98 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800F8CB4;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8CB4 => {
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
                cur_pc = if b_taken { 0x800F8D20 } else { 0x800F8D00 };
            }
            0x800F8D00 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F8D24 } else { 0x800F8D08 };
            }
            0x800F8D08 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F8D14;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800F8D14 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F8D20;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800F8D20 => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = 0x800F8D24;
            }
            0x800F8D24 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x800F8D98; return; }
                cur_pc = 0x800F8D2C;
            }
            0x800F8D2C => {
                cyc += 27;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182C84;
                p.r[3] = p.r[21] << 2;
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
                p.r[2] = 0x000000BE;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F8E08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8d98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F8D98 => {
                cyc += 28;
                p.r[9] = 0x80180000;
                p.r[9] = 0x80182C70;
                p.r[3] = p.r[21] << 2;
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
                p.r[10] = 0x000000BE;
                p.r[9] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                cur_pc = 0x800F8E08;
            }
            0x800F8E08 => {
                cyc += 2;
                p.r[31] = 0x800F8E10;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F8E10 => {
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
                cur_pc = 0x800F8E4C;
            }
            0x800F8E4C => {
                cyc += 2;
                p.r[31] = 0x800F8E54;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8E54 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182FA8;
                p.r[31] = 0x800F8E84;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8E84 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[31] = 0x800F8E94;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8E94 => {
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
                p.r[6] = p.r[17].wrapping_add(0xFFFFFF68);
                cur_pc = if b_taken { 0x800F8F0C } else { 0x800F8ED8 };
            }
            0x800F8ED8 => {
                cyc += 13;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17].wrapping_add(p.r[16]);
                p.r[5] = p.r[5].wrapping_add(0x00000034);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x000000F8;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = 0x000000C7;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800F8F44;
            }
            0x800F8F0C => {
                cyc += 14;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0x000000F4;
                p.r[8] = 0x000000C7;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x000000F8;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                cur_pc = 0x800F8F44;
            }
            0x800F8F44 => {
                cyc += 2;
                p.r[31] = 0x800F8F4C;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F8F4C => {
                cyc += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182FF0;
                p.r[31] = 0x800F8F7C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F8F7C => {
                cyc += 2;
                p.r[31] = 0x800F8F84;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CD08; return;
            }
            0x800F8F84 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F8F90 } else { 0x800F8F8C };
            }
            0x800F8F8C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F8F90;
            }
            0x800F8F90 => {
                cyc += 14;
                p.r[4] = p.r[2];
                p.r[5] = 0x000000D8;
                p.r[6] = 0x000000DF;
                p.r[7] = p.r[17].wrapping_add(0xFFFFFF70);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFED0);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFAC);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800F8FC8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.cycles = cyc; p.pc = 0x800FB768; return;
            }
            0x800F8FC8 => {
                cyc += 2;
                p.r[31] = 0x800F8FD0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80129B20; return;
            }
            0x800F8FD0 => {
                cyc += 9;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000024;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0x00000096;
                p.r[7] = 0x00000024;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F8FF4;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800F8FF4 => {
                cyc += 13;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000032;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0x000000D4;
                p.r[7] = 0x80180000;
                p.r[7] = 0x8018208C;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182098;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9028;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x80113A14; return;
            }
            0x800F9028 => {
                cyc += 2;
                p.r[31] = 0x800F9030;
                p.cycles = cyc; p.pc = 0x800D1C00; return;
            }
            0x800F9030 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F9044 } else { 0x800F9038 };
            }
            0x800F9038 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9044;
                p.cycles = cyc; p.pc = 0x800FBB0C; return;
            }
            0x800F9044 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9050;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800F9050 => {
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
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9084(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F9084 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801828D0;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000538), p.r[4]);
                p.r[31] = 0x800F90D8;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800F90D8 => {
                cyc += 2;
                p.r[31] = 0x800F90E0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F90E0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = if b_taken { 0x800F9104 } else { 0x800F90F8 };
            }
            0x800F90F8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9104;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FBE68; return;
            }
            0x800F9104 => {
                cyc += 2;
                p.r[31] = 0x800F910C;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800F910C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F918C } else { 0x800F9118 };
            }
            0x800F9118 => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                cur_pc = if b_taken { 0x800F9180 } else { 0x800F9120 };
            }
            0x800F9120 => {
                cyc += 2;
                p.r[31] = 0x800F9128;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129B20; return;
            }
            0x800F9128 => {
                cyc += 9;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000024;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0x00000096;
                p.r[7] = 0x00000024;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F914C;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800F914C => {
                cyc += 13;
                p.r[4] = 0x00000002;
                p.r[5] = 0x0000000B;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0x000000DE;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80182160;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018216C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9180;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x801139D8; return;
            }
            0x800F9180 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F918C;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FD0D0; return;
            }
            0x800F918C => {
                cyc += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F91C4;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800F91C4 => {
                cyc += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F9210 } else { 0x800F9200 };
            }
            0x800F9200 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x0000002E;
                cur_pc = if b_taken { 0x800F9214 } else { 0x800F9208 };
            }
            0x800F9208 => {
                cyc += 2;
                p.r[3] = p.r[20];
                cur_pc = 0x800F9214;
            }
            0x800F9210 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F9214;
            }
            0x800F9214 => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F93DC; return; }
                cur_pc = 0x800F9220;
            }
            0x800F9220 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                cur_pc = if b_taken { 0x800F92B8 } else { 0x800F9238 };
            }
            0x800F9238 => {
                cyc += 32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x00000070;
                p.r[4] = 0x00000096;
                p.r[5] = 0x0000009E;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x0000009B;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000006F;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000095;
                p.r[4] = 0x0000009F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x0000009C;
                p.cycles = cyc; p.pc = 0x800F9334; return;
            }
            0x800F92B8 => {
                cyc += 31;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x00000070;
                p.r[4] = 0x000000B2;
                p.r[5] = 0x0000009E;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x000000B7;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000006F;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x000000B1;
                p.r[4] = 0x0000009F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x000000B8;
                p.cycles = cyc; p.pc = 0x800F9334; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9334(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F9334 => {
                cyc += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8];
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = 0x801829A4;
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800F93B0;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800F93B0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F93BC;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F93BC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800F93CC;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F93CC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800F93DC;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F93DC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x800F9768; return; }
                cur_pc = 0x800F93F4;
            }
            0x800F93F4 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F9718; return; }
                cur_pc = 0x800F9424;
            }
            0x800F9424 => {
                cyc += 11;
                p.r[18] = 0x80180000;
                p.r[18] = 0x801829F0;
                p.r[22] = 0x000000A2;
                p.r[17] = p.r[5];
                p.r[16] = p.r[17];
                p.r[30] = p.r[16];
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                cur_pc = 0x800F9450;
            }
            0x800F9450 => {
                cyc += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F96A4; return; }
                cur_pc = 0x800F9478;
            }
            0x800F9478 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800F94CC } else { 0x800F9490 };
            }
            0x800F9490 => {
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
                cur_pc = 0x800F94D8;
            }
            0x800F94CC => {
                cyc += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                cur_pc = 0x800F94D8;
            }
            0x800F94D8 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F9504 } else { 0x800F94F0 };
            }
            0x800F94F0 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = if b_taken { 0x800F9508 } else { 0x800F94F8 };
            }
            0x800F94F8 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F9504;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800F9504 => {
                cyc += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                cur_pc = 0x800F9508;
            }
            0x800F9508 => {
                cyc += 10;
                p.r[2] = 0x00000080;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x000000A3);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F9530;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9530 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F9548;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9548 => {
                cyc += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                cur_pc = if b_taken { 0x800F959C } else { 0x800F9568 };
            }
            0x800F9568 => {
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
                cur_pc = 0x800F95C0;
            }
            0x800F959C => {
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
                cur_pc = 0x800F95C0;
            }
            0x800F95C0 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F95EC } else { 0x800F95D8 };
            }
            0x800F95D8 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F95F0; return; }
                cur_pc = 0x800F95E0;
            }
            0x800F95E0 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F95EC;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800F95EC => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F95F0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f95f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F95F0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x800F9638 } else { 0x800F95F8 };
            }
            0x800F95F8 => {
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
                p.r[3] = 0x00000074;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                cur_pc = 0x800F9680;
            }
            0x800F9638 => {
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
                p.r[2] = 0x00000070;
                p.r[3] = 0x80182C84;
                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000074;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[22] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                cur_pc = 0x800F9680;
            }
            0x800F9680 => {
                cyc += 2;
                p.r[31] = 0x800F9688;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F9688 => {
                cyc += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80182E00;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F96A4;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F96A4 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F9450; return; }
                cur_pc = 0x800F9718;
            }
            0x800F9718 => {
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
                p.r[31] = 0x800F974C;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F974C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9758;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9758 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x800F99AC; return;
            }
            0x800F9768 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x800F99B8; return; }
                cur_pc = 0x800F97A0;
            }
            0x800F97A0 => {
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
                p.r[2] = 0x0000007B;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x000000BF;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F97F8;
                p.r[17] = p.r[17] << 3;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F97F8 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800F9814;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9814 => {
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
                cur_pc = if b_taken { 0x800F9880 } else { 0x800F9860 };
            }
            0x800F9860 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F9884 } else { 0x800F9868 };
            }
            0x800F9868 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F9874;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB588; return;
            }
            0x800F9874 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800F9880;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FB684; return;
            }
            0x800F9880 => {
                cyc += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                cur_pc = 0x800F9884;
            }
            0x800F9884 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800F98F8; return; }
                cur_pc = 0x800F988C;
            }
            0x800F988C => {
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
                p.r[2] = 0x00000074;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x000000BE;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F9968; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f98f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F98F8 => {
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
                p.r[2] = 0x00000070;
                p.r[10] = 0x000000BE;
                p.r[9] = 0x80182C84;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000074;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                cur_pc = 0x800F9968;
            }
            0x800F9968 => {
                cyc += 2;
                p.r[31] = 0x800F9970;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F9970 => {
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
                cur_pc = 0x800F99AC;
            }
            0x800F99AC => {
                cyc += 2;
                p.r[31] = 0x800F99B4;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F99B4 => {
                cyc += 1;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x800F99B8;
            }
            0x800F99B8 => {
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
                cur_pc = if b_taken { 0x800F99F0 } else { 0x800F99EC };
            }
            0x800F99EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F99EC); return;
            }
            0x800F99F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F9A08 } else { 0x800F99FC };
            }
            0x800F99FC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F9A08 } else { 0x800F9A04 };
            }
            0x800F9A04 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F9A04); return;
            }
            0x800F9A08 => {
                cyc += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800F9A14;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800F9A14 => {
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
                cur_pc = if b_taken { 0x800F9A60 } else { 0x800F9A50 };
            }
            0x800F9A50 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000046;
                cur_pc = if b_taken { 0x800F9A64 } else { 0x800F9A58 };
            }
            0x800F9A58 => {
                cyc += 2;
                p.r[3] = p.r[20];
                cur_pc = 0x800F9A64;
            }
            0x800F9A60 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F9A64;
            }
            0x800F9A64 => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                p.r[2] = p.r[19] << 4;
                cur_pc = if b_taken { 0x800F9B14 } else { 0x800F9A70 };
            }
            0x800F9A70 => {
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
                p.r[5] = 0x00000053;
                p.r[3] = 0x00000014;
                p.r[4] = 0x00000099;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = 0x0000001E;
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
                p.r[31] = 0x800F9B08;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800F9B08 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9B14;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9B14 => {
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
                p.r[6] = 0x00000052;
                p.r[2] = 0x00000013;
                p.r[3] = 0x0000009A;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x0000001F;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800F9B78;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9B78 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800F9B88;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9B88 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000670);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[2] = 0x0000000B;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x000000CD;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F9BAC;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9BAC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000684);
                p.r[31] = 0x800F9BBC;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9BBC => {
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
                p.cycles = cyc; p.pc = if b_taken { 0x800F9C34 } else { 0x800F9C00 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9c00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F9C00 => {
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
                p.r[3] = 0x000000CC;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800F9C6C;
            }
            0x800F9C34 => {
                cyc += 14;
                p.r[5] = p.r[17].wrapping_add(0x00000690);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0x00000022;
                p.r[8] = 0x000000CC;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0x00000026;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                cur_pc = 0x800F9C6C;
            }
            0x800F9C6C => {
                cyc += 2;
                p.r[31] = 0x800F9C74;
                p.cycles = cyc; p.pc = 0x8014E194; return;
            }
            0x800F9C74 => {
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
                p.r[31] = 0x800F9CA4;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9CA4 => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0x0000009D;
                cur_pc = if b_taken { 0x800F9D08 } else { 0x800F9CAC };
            }
            0x800F9CAC => {
                cyc += 23;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = 0x80183EE8;
                p.r[3] = 0x000000A3;
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBC, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBC, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBD, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBD, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBE, 0, p.r[2] as u16);
                p.r[2] = 0x000000F0;
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBE, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBF, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60FBF, 16, p.r[2] as u16);
                p.r[31] = 0x800F9D08;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800F9D08 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9D14;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800F9D14 => {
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
            0x800F9D48 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801828D0;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000538), p.r[4]);
                p.r[31] = 0x800F9D9C;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800F9D9C => {
                cyc += 2;
                p.r[31] = 0x800F9DA4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F9DA4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = if b_taken { 0x800F9DC8 } else { 0x800F9DBC };
            }
            0x800F9DBC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9DC8;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FBE68; return;
            }
            0x800F9DC8 => {
                cyc += 2;
                p.r[31] = 0x800F9DD0;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800F9DD0 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F9E50 } else { 0x800F9DDC };
            }
            0x800F9DDC => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                cur_pc = if b_taken { 0x800F9E44 } else { 0x800F9DE4 };
            }
            0x800F9DE4 => {
                cyc += 2;
                p.r[31] = 0x800F9DEC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129B20; return;
            }
            0x800F9DEC => {
                cyc += 9;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000024;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0x00000096;
                p.r[7] = 0x00000024;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F9E10;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800F9E10 => {
                cyc += 13;
                p.r[4] = 0x00000002;
                p.r[5] = 0x0000000B;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0x0000006B;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80182234;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182240;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9E44;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x801139D8; return;
            }
            0x800F9E44 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9E50;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800FD0D0; return;
            }
            0x800F9E50 => {
                cyc += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F9E88;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800F9E88 => {
                cyc += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F9ED4 } else { 0x800F9EC4 };
            }
            0x800F9EC4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x0000002E;
                if b_taken { p.cycles = cyc; p.pc = 0x800F9ED8; return; }
                cur_pc = 0x800F9ECC;
            }
            0x800F9ECC => {
                cyc += 2;
                p.r[3] = p.r[20];
                p.cycles = cyc; p.pc = 0x800F9ED8; return;
            }
            0x800F9ED4 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F9ED8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9ed8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F9ED8 => {
                cyc += 3;
                p.r[20] = p.r[3];
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FA0A0; return; }
                cur_pc = 0x800F9EE4;
            }
            0x800F9EE4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                cur_pc = if b_taken { 0x800F9F7C } else { 0x800F9EFC };
            }
            0x800F9EFC => {
                cyc += 32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x0000010F;
                p.r[4] = 0x00000023;
                p.r[5] = 0x0000013D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x00000028;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000010E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000022;
                p.r[4] = 0x0000013E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000029;
                cur_pc = 0x800F9FF8;
            }
            0x800F9F7C => {
                cyc += 31;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801829A4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x0000010F;
                p.r[4] = 0x0000003F;
                p.r[5] = 0x0000013D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x00000044;
                p.r[6] = 0x801829C8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x0000010E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x0000003E;
                p.r[4] = 0x0000013E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000045;
                cur_pc = 0x800F9FF8;
            }
            0x800F9FF8 => {
                cyc += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8];
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = 0x801829A4;
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800FA074;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

