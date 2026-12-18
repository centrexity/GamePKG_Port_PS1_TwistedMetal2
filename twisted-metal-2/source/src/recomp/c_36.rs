// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80114E74 {
        if v_pc >= 0x801140BC && v_pc <= 0x80114318 { f_801140bc(p); return; }
        if v_pc >= 0x80114330 && v_pc <= 0x801145D0 { f_80114330(p); return; }
        if v_pc >= 0x801145E8 && v_pc <= 0x8011486C { f_801145e8(p); return; }
        if v_pc >= 0x8011487C && v_pc <= 0x80114A50 { f_8011487c(p); return; }
        if v_pc >= 0x80114A58 && v_pc <= 0x80114BA8 { f_80114a58(p); return; }
        if v_pc >= 0x80114BB0 && v_pc <= 0x80114CB4 { f_80114bb0(p); return; }
        if v_pc >= 0x80114CC0 && v_pc <= 0x80114E68 { f_80114cc0(p); return; }
    } else {
        if v_pc >= 0x80114E74 && v_pc <= 0x80115128 { f_80114e74(p); return; }
        if v_pc >= 0x80115130 && v_pc <= 0x801152E0 { f_80115130(p); return; }
        if v_pc >= 0x80115304 && v_pc <= 0x80115590 { f_80115304(p); return; }
        if v_pc >= 0x80115600 && v_pc <= 0x8011582C { f_80115600(p); return; }
        if v_pc >= 0x80115840 && v_pc <= 0x80115A94 { f_80115840(p); return; }
        if v_pc >= 0x80115AB0 && v_pc <= 0x80115BDC { f_80115ab0(p); return; }
        if v_pc >= 0x80115BE4 && v_pc <= 0x80115D20 { f_80115be4(p); return; }
        if v_pc >= 0x80115DE0 && v_pc <= 0x80115DE0 { f_80115de0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801140bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801140BC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x8011419C } else { 0x801140D4 };
            }
            0x801140D4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = p.r32(p.r[2]);
                p.r[31] = 0x801140EC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801140EC => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80114100;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8013E8B0; return;
            }
            0x80114100 => {
                cyc += 17;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x000003C0);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[4] = p.r[22];
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[6] as u16);
                p.r[2] = p.r[2].wrapping_add(0x00000100);
                p.r[31] = 0x80114144;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80114144 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.r[31] = 0x80114158;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144978; return;
            }
            0x80114158 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = p.r[2] & 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0x000003C0;
                cur_pc = if b_taken { 0x8011418C } else { 0x80114174 };
            }
            0x80114174 => {
                cyc += 3;
                p.r[6] = 0x000001FF;
                p.r[31] = 0x80114180;
                p.r[6] = p.r[6].wrapping_sub(p.r[18]);
                p.cycles = cyc; p.pc = 0x8014DC7C; return;
            }
            0x80114180 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = p.r[2] & 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                cur_pc = 0x8011418C;
            }
            0x8011418C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x00000004;
                cur_pc = 0x8011419C;
            }
            0x8011419C => {
                cyc += 9;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801141E0 } else { 0x801141C0 };
            }
            0x801141C0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x00007246), p.r[2] as u16);
                cur_pc = 0x801141EC;
            }
            0x801141E0 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x00007246), 0u32 as u16);
                cur_pc = 0x801141EC;
            }
            0x801141EC => {
                cyc += 2;
                p.r[31] = 0x801141F4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x801141F4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80114200;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C7C; return;
            }
            0x80114200 => {
                cyc += 17;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801871E4;
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.w8(p.r[17].wrapping_add(0x0000000C), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000000D), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[21] = p.r[21].wrapping_add(0x0000000C);
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[20] = p.r[20].wrapping_add(0x00000014);
                p.r[19] = p.r[19].wrapping_add(0x00000008);
                p.r[31] = 0x80114244;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x80114244 => {
                cyc += 2;
                p.r[31] = 0x8011424C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8011424C => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801140BC } else { 0x80114258 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114258 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[29] = p.r[29].wrapping_add(0x000000C0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114284 => {
                cyc += 11;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187238;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000004), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[7] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801142B0 => {
                cyc += 8;
                p.r[5] = p.r[4] << 2;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187238;
                p.r[4] = if p.r[4] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                if b_taken { p.cycles = cyc; p.pc = 0x80114378; return; }
                cur_pc = 0x801142D0;
            }
            0x801142D0 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF214));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801142E8 => {
                cyc += 6;
                p.r[2] = 0x0000005D;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x0000001E;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000017;
                p.cycles = cyc; p.pc = 0x80114374; return;
            }
            0x80114300 => {
                cyc += 6;
                p.r[2] = 0x00000073;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x0000003D;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x0000001B;
                p.cycles = cyc; p.pc = 0x80114374; return;
            }
            0x80114318 => {
                cyc += 6;
                p.r[2] = 0x00000073;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000019;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80114374; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114330(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80114330 => {
                cyc += 2;
                p.r[2] = 0x00000080;
                cur_pc = 0x8011436C;
            }
            0x80114338 => {
                cyc += 6;
                p.r[2] = 0x00000064;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x0000001E;
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                cur_pc = 0x80114374;
            }
            0x80114350 => {
                cyc += 6;
                p.r[2] = 0x00000073;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000054;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000023;
                cur_pc = 0x80114374;
            }
            0x80114368 => {
                cyc += 1;
                p.r[2] = 0x00000032;
                cur_pc = 0x8011436C;
            }
            0x8011436C => {
                cyc += 2;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80114374;
            }
            0x80114374 => {
                cyc += 1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                cur_pc = 0x80114378;
            }
            0x80114378 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114380 => {
                cyc += 43;
                p.r[3] = 0x00000000;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8018740C;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801873D0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBF, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC0, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC1, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC2, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC3, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC4, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC5, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC6, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC7, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC8, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CC9, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCA, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCB, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCC, 0u32);
                p.w32(p.r[28].wrapping_add(0x0000057C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000580), 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCD, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCE, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CCF, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CD0, 0u32);
                cur_pc = 0x8011442C;
            }
            0x8011442C => {
                cyc += 7;
                p.w32(p.r[4], 0u32);
                p.w32(p.r[5], 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011442C } else { 0x80114448 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114448 => {
                cyc += 16;
                p.r[3] = 0x00000000;
                p.r[7] = 0x80180000;
                p.r[7] = 0x801879E8;
                p.r[6] = 0x80180000;
                p.r[6] = 0x801879D4;
                p.r[5] = 0x80180000;
                p.r[5] = 0x801879C0;
                p.r[4] = 0x80180000;
                p.r[4] = 0x801879AC;
                p.r[2] = 0x0000000B;
                p.w32(p.r[28].wrapping_add(0x000005A0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005A4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005B4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005BC), 0u32);
                cur_pc = 0x80114488;
            }
            0x80114488 => {
                cyc += 11;
                p.w32(p.r[4], 0u32);
                p.w32(p.r[5], 0u32);
                p.w32(p.r[6], 0u32);
                p.w32(p.r[7], 0u32);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80114488 } else { 0x801144B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801144B4 => {
                cyc += 5;
                p.r[3] = 0x00000000;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                cur_pc = 0x801144C8;
            }
            0x801144C8 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007384), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801144C8 } else { 0x801144F0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801144F0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801144F8 => {
                cyc += 18;
                p.r[2] = 0x92490000;
                p.r[2] = 0x92492493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001A4));
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A4), p.r[3]);
                cur_pc = 0x80114540;
            }
            0x80114540 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x80114548;
            }
            0x80114548 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80114548 } else { 0x80114568 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114568 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                cur_pc = if b_taken { 0x80114540 } else { 0x80114580 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114580 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A4));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x801872FC;
                p.r[31] = 0x8011459C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x8011459C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801145C0 } else { 0x801145AC };
            }
            0x801145AC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000005;
                p.r[31] = 0x801145C0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x801145C0 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011459C } else { 0x801145D0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801145D0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801145e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801145E8 => {
                cyc += 18;
                p.r[2] = 0x92490000;
                p.r[2] = 0x92492493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001A8));
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A8), p.r[3]);
                cur_pc = 0x80114630;
            }
            0x80114630 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x80114638;
            }
            0x80114638 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80114638 } else { 0x80114658 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114658 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                cur_pc = if b_taken { 0x80114630 } else { 0x80114670 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114670 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A8));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8018731C;
                p.r[31] = 0x8011468C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x8011468C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801146B0 } else { 0x8011469C };
            }
            0x8011469C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000005;
                p.r[31] = 0x801146B0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x801146B0 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011468C } else { 0x801146C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801146C0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801146D8 => {
                cyc += 18;
                p.r[2] = 0x92490000;
                p.r[2] = 0x92492493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001AC));
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001AC), p.r[3]);
                cur_pc = 0x80114720;
            }
            0x80114720 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x80114728;
            }
            0x80114728 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80114728 } else { 0x80114748 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114748 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                cur_pc = if b_taken { 0x80114720 } else { 0x80114760 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114760 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001AC));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8018730C;
                p.r[31] = 0x8011477C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x8011477C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801147A0 } else { 0x8011478C };
            }
            0x8011478C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000005;
                p.r[31] = 0x801147A0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x801147A0 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011477C } else { 0x801147B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801147B0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801147C8 => {
                cyc += 18;
                p.r[2] = 0x92490000;
                p.r[2] = 0x92492493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001B0));
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001B0), p.r[3]);
                cur_pc = 0x80114810;
            }
            0x80114810 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x80114818;
            }
            0x80114818 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80114818 } else { 0x80114838 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114838 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                cur_pc = if b_taken { 0x80114810 } else { 0x80114850 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114850 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001B0));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80187334;
                p.r[31] = 0x8011486C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x8011486C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80114890 } else { 0x8011487C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011487c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011487C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000005;
                p.r[31] = 0x80114890;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x80114890 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8011486C; return; }
                cur_pc = 0x801148A0;
            }
            0x801148A0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801148B8 => {
                cyc += 18;
                p.r[2] = 0x92490000;
                p.r[2] = 0x92492493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001B4));
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001B4), p.r[3]);
                cur_pc = 0x80114900;
            }
            0x80114900 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x80114908;
            }
            0x80114908 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80114908 } else { 0x80114928 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114928 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                cur_pc = if b_taken { 0x80114900 } else { 0x80114940 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114940 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001B4));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80180F50;
                p.r[31] = 0x8011495C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x8011495C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80114980 } else { 0x8011496C };
            }
            0x8011496C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000005;
                p.r[31] = 0x80114980;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x80114980 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011495C } else { 0x80114990 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114990 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801149A8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801149B0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801149B8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80114A00 } else { 0x801149C0 };
            }
            0x801149C0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114A00 } else { 0x801149D4 };
            }
            0x801149D4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80114A00 } else { 0x801149F0 };
            }
            0x801149F0 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801872F8;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80114A00;
            }
            0x80114A00 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114A08 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80114A50 } else { 0x80114A10 };
            }
            0x80114A10 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114A50 } else { 0x80114A24 };
            }
            0x80114A24 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80114A50 } else { 0x80114A40 };
            }
            0x80114A40 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187318;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80114A50;
            }
            0x80114A50 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114a58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80114A58 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80114AA0 } else { 0x80114A60 };
            }
            0x80114A60 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114AA0 } else { 0x80114A74 };
            }
            0x80114A74 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80114AA0 } else { 0x80114A90 };
            }
            0x80114A90 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187308;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80114AA0;
            }
            0x80114AA0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114AA8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80114AF0 } else { 0x80114AB0 };
            }
            0x80114AB0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114AF0 } else { 0x80114AC4 };
            }
            0x80114AC4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80114AF0 } else { 0x80114AE0 };
            }
            0x80114AE0 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187330;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80114AF0;
            }
            0x80114AF0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114AF8 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80114B40 } else { 0x80114B00 };
            }
            0x80114B00 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114B40 } else { 0x80114B14 };
            }
            0x80114B14 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x80114B40 } else { 0x80114B30 };
            }
            0x80114B30 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180F4C;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80114B40;
            }
            0x80114B40 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114B48 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80114B58;
                p.cycles = cyc; p.pc = 0x801149A8; return;
            }
            0x80114B58 => {
                cyc += 2;
                p.r[31] = 0x80114B60;
                p.cycles = cyc; p.pc = 0x80114D08; return;
            }
            0x80114B60 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114B70 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000020;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80114B94 } else { 0x80114B84 };
            }
            0x80114B84 => {
                cyc += 2;
                p.r[31] = 0x80114B8C;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x801144F8; return;
            }
            0x80114B8C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80114C48; return;
            }
            0x80114B94 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x000000C0;
                if b_taken { p.cycles = cyc; p.pc = 0x80114BB0; return; }
                cur_pc = 0x80114BA0;
            }
            0x80114BA0 => {
                cyc += 2;
                p.r[31] = 0x80114BA8;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x801148B8; return;
            }
            0x80114BA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80114C48; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114bb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80114BB0 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x000000E0;
                cur_pc = if b_taken { 0x80114BC8 } else { 0x80114BB8 };
            }
            0x80114BB8 => {
                cyc += 2;
                p.r[31] = 0x80114BC0;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x801146D8; return;
            }
            0x80114BC0 => {
                cyc += 2;
                cur_pc = 0x80114C48;
            }
            0x80114BC8 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x80114BE0 } else { 0x80114BD0 };
            }
            0x80114BD0 => {
                cyc += 2;
                p.r[31] = 0x80114BD8;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x801145E8; return;
            }
            0x80114BD8 => {
                cyc += 2;
                cur_pc = 0x80114C48;
            }
            0x80114BE0 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                cur_pc = if b_taken { 0x80114BF8 } else { 0x80114BE8 };
            }
            0x80114BE8 => {
                cyc += 2;
                p.r[31] = 0x80114BF0;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x801147C8; return;
            }
            0x80114BF0 => {
                cyc += 2;
                cur_pc = 0x80114C48;
            }
            0x80114BF8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80114C48 } else { 0x80114C04 };
            }
            0x80114C04 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187344;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16]);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x80114C20 } else { 0x80114C1C };
            }
            0x80114C1C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80114C20;
            }
            0x80114C20 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = if (p.r[2] as i32) < 321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80114C48 } else { 0x80114C3C };
            }
            0x80114C3C => {
                cyc += 2;
                p.r[31] = 0x80114C44;
                p.cycles = cyc; p.pc = 0x80124800; return;
            }
            0x80114C44 => {
                cyc += 1;
                p.w32(p.r[16], 0u32);
                cur_pc = 0x80114C48;
            }
            0x80114C48 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114C5C => {
                cyc += 3;
                p.r[7] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[3] = 0x00000000;
                cur_pc = 0x80114C68;
            }
            0x80114C68 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80114CA8 } else { 0x80114C74 };
            }
            0x80114C74 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007384));
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80114C9C } else { 0x80114C8C };
            }
            0x80114C8C => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), p.r[5]);
                p.r[7] = 0x00000001;
                cur_pc = 0x80114C9C;
            }
            0x80114C9C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                let b_taken = p.r[7] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80114C68 } else { 0x80114CA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114CA8 => {
                cyc += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[6] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80114D00; return; }
                cur_pc = 0x80114CB0;
            }
            0x80114CB0 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80114CB4;
            }
            0x80114CB4 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80114D00 } else { 0x80114CC0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114cc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80114CC0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007380));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80114CF4 } else { 0x80114CD8 };
            }
            0x80114CD8 => {
                cyc += 7;
                p.r[7] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), p.r[5]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007384), p.r[4]);
                cur_pc = 0x80114CF4;
            }
            0x80114CF4 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                let b_taken = p.r[7] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x80114CB4; return; }
                cur_pc = 0x80114D00;
            }
            0x80114D00 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114D08 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = 0x00000000;
                cur_pc = 0x80114D20;
            }
            0x80114D20 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187380;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80114DA8 } else { 0x80114D3C };
            }
            0x80114D3C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80114D94 } else { 0x80114D60 };
            }
            0x80114D60 => {
                cyc += 2;
                p.r[31] = 0x80114D68;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80114D68 => {
                cyc += 10;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80114D94 } else { 0x80114D90 };
            }
            0x80114D90 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x80114D94;
            }
            0x80114D94 => {
                cyc += 2;
                p.r[31] = 0x80114D9C;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x80114D9C => {
                cyc += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80114DA8;
            }
            0x80114DA8 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] << 3;
                cur_pc = if b_taken { 0x80114D20 } else { 0x80114DB8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80114DB8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114DD0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80114DE4 } else { 0x80114DDC };
            }
            0x80114DDC => {
                cyc += 2;
                p.r[6] = 0x00000001;
                cur_pc = 0x80114DF0;
            }
            0x80114DE4 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[6] != p.r[2];
                p.r[6] = 0x00000002;
                cur_pc = if b_taken { 0x80114DF8 } else { 0x80114DF0 };
            }
            0x80114DF0 => {
                cyc += 2;
                p.r[31] = 0x80114DF8;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x80114DF8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114E08 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114E10 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801873D0;
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80114E74; return; }
                cur_pc = 0x80114E40;
            }
            0x80114E40 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80114E74; return; }
                cur_pc = 0x80114E5C;
            }
            0x80114E5C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80114E68;
                p.cycles = cyc; p.pc = 0x80151338; return;
            }
            0x80114E68 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80114E74;
                p.cycles = cyc; p.pc = 0x801512F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114e74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80114E74 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114E88 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801873D0;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80114EDC } else { 0x80114EB4 };
            }
            0x80114EB4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80114EDC } else { 0x80114ED0 };
            }
            0x80114ED0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4]);
                p.r[31] = 0x80114EDC;
                p.cycles = cyc; p.pc = 0x80151338; return;
            }
            0x80114EDC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114EEC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                cur_pc = if b_taken { 0x80114F1C } else { 0x80114F00 };
            }
            0x80114F00 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80114F1C } else { 0x80114F0C };
            }
            0x80114F0C => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801873D0;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[5]);
                cur_pc = 0x80114F1C;
            }
            0x80114F1C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80114F24 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                cur_pc = if b_taken { 0x80114F60 } else { 0x80114F48 };
            }
            0x80114F48 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[13] = p.r[4].wrapping_add(0x000005A4);
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[20] = ((p.r[2] as i32) >> 4) as u32;
                cur_pc = 0x80114F74;
            }
            0x80114F60 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[13] = p.r[4].wrapping_add(0x000005E4);
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[20] = ((p.r[2] as i32) >> 4) as u32;
                cur_pc = 0x80114F74;
            }
            0x80114F74 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801873D0;
                p.r[3] = p.r[20] << 2;
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[19]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80115160; return; }
                cur_pc = 0x80114F94;
            }
            0x80114F94 => {
                cyc += 48;
                p.r[9] = p.r16(p.r[13].wrapping_add(0x0000003C)) as u32;
                p.r[11] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[10] = p.r16(p.r[13].wrapping_add(0x00000084)) as u32;
                p.r[12] = p.r16(p.r[13].wrapping_add(0x00000114)) as u32;
                p.r[2] = p.r32(p.r[13].wrapping_add(0x0000012C));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E4));
                p.r[16] = p.r[18].wrapping_add(0x00000050);
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000130));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E8));
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.r[11] = p.r[11] << 16;
                p.r[11] = ((p.r[11] as i32) >> 16) as u32;
                p.r[9] = p.r[9].wrapping_add(p.r[11]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[10] = ((p.r[10] as i32) >> 16) as u32;
                p.r[12] = p.r[12] << 16;
                p.r[12] = ((p.r[12] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[13].wrapping_add(0x00000114)) as u32;
                p.r[5] = p.r32(p.r[13].wrapping_add(0x00000134));
                p.r[3] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[4] = p.r32(p.r[13].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E4));
                p.r[10] = p.r[10].wrapping_add(p.r[12]);
                p.r[10] = ((p.r[10] as i32) >> 1) as u32;
                p.r[9] = p.r[9].wrapping_add(p.r[10]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E8));
                p.r[21] = ((p.r[9] as i32) >> 1) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = 0x80115054;
            }
            0x80115054 => {
                cyc += 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[8] = p.r16(p.r[13].wrapping_add(0x0000003C)) as u32;
                p.r[7] = p.r32(p.r[13].wrapping_add(0x0000005C));
                p.r[2] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000EC));
                p.r[8] = p.r[8] << 16;
                p.r[8] = ((p.r[8] as i32) >> 16) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[31] = 0x80115090;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[7]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80115090 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x801150A0;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x801150A0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x801150B0;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801150B0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[31] = 0x801150C0;
                p.r[16] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801150C0 => {
                cyc += 9;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[16] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[5] = p.r32(p.r[19]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801150E4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x801150E4 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[3] = p.r32(p.r[19]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x000000A0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0x000000B0;
                if b_taken { p.cycles = cyc; p.pc = 0x80115130; return; }
                cur_pc = 0x80115110;
            }
            0x80115110 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0x00000040;
                if b_taken { p.cycles = cyc; p.pc = 0x80115130; return; }
                cur_pc = 0x80115118;
            }
            0x80115118 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0x000000C0;
                if b_taken { p.cycles = cyc; p.pc = 0x80115130; return; }
                cur_pc = 0x80115120;
            }
            0x80115120 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0x00000060;
                if b_taken { p.cycles = cyc; p.pc = 0x80115130; return; }
                cur_pc = 0x80115128;
            }
            0x80115128 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x80115154 } else { 0x80115130 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115130(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115130 => {
                cyc += 9;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801873D0;
                p.r[2] = p.r[20] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r[21].wrapping_add(0x00000003);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x80115160;
            }
            0x80115154 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19]);
                                p.w32(p.r[2].wrapping_add(0x00000020), p.r[21]);
                cur_pc = 0x80115160;
            }
            0x80115160 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115188 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4];
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x801151C0 } else { 0x80115198 };
            }
            0x80115198 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0xFFFFFF8F;
                cur_pc = if b_taken { 0x801151C0 } else { 0x801151AC };
            }
            0x801151AC => {
                cyc += 5;
                p.r[4] = 0xFFFFFF8F;
                p.w32(p.r[28].wrapping_add(0x000005A0), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[2]);
                p.r[31] = 0x801151C0;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x801151C0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801151D0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4];
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80115208 } else { 0x801151E0 };
            }
            0x801151E0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000002E3;
                cur_pc = if b_taken { 0x80115208 } else { 0x801151F4 };
            }
            0x801151F4 => {
                cyc += 5;
                p.r[4] = 0x000002E3;
                p.w32(p.r[28].wrapping_add(0x000005A4), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[2]);
                p.r[31] = 0x80115208;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80140C64; return;
            }
            0x80115208 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115218 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005A8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115224 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005AC));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115230 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005A0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x8011525C } else { 0x80115240 };
            }
            0x80115240 => {
                cyc += 7;
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[31] = 0x8011525C;
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8011525C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011526C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005A4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x80115298 } else { 0x8011527C };
            }
            0x8011527C => {
                cyc += 7;
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[31] = 0x80115298;
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80115298 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801152A8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                cur_pc = if b_taken { 0x801152D8 } else { 0x801152BC };
            }
            0x801152BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x801152D8 } else { 0x801152C8 };
            }
            0x801152C8 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018740C;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[5]);
                cur_pc = 0x801152D8;
            }
            0x801152D8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801152E0 => {
                cyc += 9;
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018740C;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80115308 } else { 0x80115304 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115304(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115304 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[4]);
                cur_pc = 0x80115308;
            }
            0x80115308 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115310 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                p.r[3] = 0x00000000;
                cur_pc = 0x80115318;
            }
            0x80115318 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00007934), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00007938), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007954), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000028);
                cur_pc = if b_taken { 0x80115318 } else { 0x8011534C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011534C => {
                cyc += 7;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80187934;
                p.r[9] = 0x8018795C;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[4] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0x80187984;
                if b_taken { p.cycles = cyc; p.pc = 0x80115664; return; }
                cur_pc = 0x80115368;
            }
            0x80115368 => {
                cyc += 7;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF230));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115384 => {
                cyc += 22;
                p.r[7] = 0x000003F8;
                p.r[6] = 0x00000108;
                p.r[5] = 0x00000C48;
                p.r[4] = 0x00001110;
                p.r[3] = 0x00000168;
                p.r[2] = 0x00000001;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[7]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[5]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[3]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[7]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[6]);
                p.w8(p.r[9].wrapping_add(0x00000002), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80115664; return;
            }
            0x801153DC => {
                cyc += 25;
                p.r[2] = 0x00000130;
                p.r[4] = 0x00003778;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x000000D0;
                p.r[3] = 0xFFFFE4C8;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00002478;
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[3]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000088;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00002260;
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x000000A8;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFF88;
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x000000D8;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[4]);
                cur_pc = 0x801154A0;
            }
            0x80115440 => {
                cyc += 24;
                p.r[2] = 0x00000320;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000AE0;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x000012F0;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00003AE0;
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0xFFFFF290;
                p.r[3] = 0x00000FB0;
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[3]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00003B98;
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0xFFFFF550;
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x00000700;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x000000C0;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000012D0;
                cur_pc = 0x801154A0;
            }
            0x801154A0 => {
                cyc += 4;
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80115664; return;
            }
            0x801154B0 => {
                cyc += 25;
                p.r[2] = 0xFFFFFE80;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00001EF0;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x000000C0;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00001DA0;
                p.w32(p.r[8].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000340;
                p.r[4] = 0x00000002;
                p.r[3] = 0xFFFFE800;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x000000E8;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000540;
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[4] as u8);
                p.cycles = cyc; p.pc = 0x80115664; return;
            }
            0x80115514 => {
                cyc += 31;
                p.r[2] = 0x000004C0;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x000006F0;
                p.r[4] = 0x00000002;
                p.r[6] = 0xFFFFF598;
                p.r[5] = 0x00000420;
                p.r[3] = 0xFFFFED40;
                p.w32(p.r[8].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x00000190;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[6]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[7].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[7].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[7].wrapping_add(0x00000018), p.r[6]);
                p.w32(p.r[7].wrapping_add(0x0000001C), p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000002), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80115664; return;
            }
            0x80115590 => {
                cyc += 28;
                p.r[2] = 0xFFFFECE0;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0xFFFFF898;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x00001918;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFEA88;
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0xFFFFF578;
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00002048;
                p.r[3] = 0x00000002;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x00001518;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[3] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000898;
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x00001900;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000578;
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000D48;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00001DC0;
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80115660; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115600(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115600 => {
                cyc += 24;
                p.r[2] = 0x000012C0;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x000011F8;
                p.r[5] = 0x00000018;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x00000FE8;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000F78;
                p.r[4] = 0x00000208;
                p.r[3] = 0x00000002;
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00001290;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[4]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[3] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0xFFFFECA0;
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x00001010;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0xFFFFEFC0;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[4]);
                cur_pc = 0x80115660;
            }
            0x80115660 => {
                cyc += 1;
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[3] as u8);
                cur_pc = 0x80115664;
            }
            0x80115664 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011566C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8011568C } else { 0x80115680 };
            }
            0x80115680 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000090));
                p.r[2] = 0x000000F0;
                cur_pc = 0x80115694;
            }
            0x8011568C => {
                cyc += 2;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                cur_pc = 0x80115694;
            }
            0x80115694 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x801156A4 } else { 0x8011569C };
            }
            0x8011569C => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x801157C0 } else { 0x801156A4 };
            }
            0x801156A4 => {
                cyc += 10;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187934;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801157C0 } else { 0x801156CC };
            }
            0x801156CC => {
                cyc += 13;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007934)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801157C0 } else { 0x80115700 };
            }
            0x80115700 => {
                cyc += 22;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w8(p.r[16], p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000004), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[6] as u8);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[5]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80115768 } else { 0x80115758 };
            }
            0x80115758 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801157C0 } else { 0x80115768 };
            }
            0x80115768 => {
                cyc += 2;
                p.r[31] = 0x80115770;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80115770 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011578C } else { 0x80115778 };
            }
            0x80115778 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[31] = 0x80115784;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80115784 => {
                cyc += 2;
                cur_pc = 0x8011579C;
            }
            0x8011578C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x8011579C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8011579C => {
                cyc += 2;
                p.r[31] = 0x801157A4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801157A4 => {
                cyc += 2;
                p.r[31] = 0x801157AC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801157AC => {
                cyc += 5;
                p.r[4] = 0x00000017;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x801157C0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801157C0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801157D4 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x80115810;
            }
            0x80115810 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187934;
                p.r[16] = p.r[30].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80115A04; return; }
                cur_pc = 0x8011582C;
            }
            0x8011582C => {
                cyc += 5;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[18].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = if b_taken { 0x80115858 } else { 0x80115840 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115840(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115840 => {
                cyc += 6;
                p.r[19] = p.r[18].wrapping_add(0x000005A4);
                p.r[20] = p.r[18].wrapping_add(0x0000014C);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x00000014);
                p.r[21] = p.r[18].wrapping_add(0x0000000C);
                cur_pc = 0x80115868;
            }
            0x80115858 => {
                cyc += 4;
                p.r[17] = p.r[18].wrapping_add(0x0000071C);
                p.r[19] = p.r[18].wrapping_add(0x000005E4);
                p.r[20] = p.r[18].wrapping_add(0x000004FC);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                cur_pc = 0x80115868;
            }
            0x80115868 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801158A4 } else { 0x80115898 };
            }
            0x80115898 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x801158A4;
            }
            0x801158A4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x0000000A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801159C0 } else { 0x801158BC };
            }
            0x801158BC => {
                cyc += 12;
                p.w32(p.r[20].wrapping_add(0x000000A0), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[17].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[17].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[19];
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x801158EC;
                p.cycles = cyc; p.pc = 0x800F34D4; return;
            }
            0x801158EC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x80115900;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x80115900 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x8011590C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x800F3628; return;
            }
            0x8011590C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x80115918;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800F3670; return;
            }
            0x80115918 => {
                cyc += 3;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[31] = 0x80115924;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800F0944; return;
            }
            0x80115924 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80115984 } else { 0x80115934 };
            }
            0x80115934 => {
                cyc += 20;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.w32(p.r[22], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.w32(p.r[22].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[22].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.w16(p.r[21], p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w16(p.r[21].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w16(p.r[21].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x80115990;
            }
            0x80115984 => {
                cyc += 3;
                p.r[5] = p.r[23] << 16;
                p.r[31] = 0x80115990;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80115A48; return;
            }
            0x80115990 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x801159C0;
            }
            0x801159C0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x0000000B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801159DC } else { 0x801159D8 };
            }
            0x801159D8 => {
                cyc += 1;
                p.w32(p.r[20].wrapping_add(0x000000A0), p.r[2]);
                cur_pc = 0x801159DC;
            }
            0x801159DC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x00000028;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80115A04 } else { 0x801159F4 };
            }
            0x801159F4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w8(p.r[16], 0u32 as u8);
                cur_pc = 0x80115A04;
            }
            0x80115A04 => {
                cyc += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[30] = p.r[30].wrapping_add(0x00000028);
                if b_taken { p.cycles = cyc; p.pc = 0x80115810; return; }
                cur_pc = 0x80115A14;
            }
            0x80115A14 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000030));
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
            0x80115A48 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80115A6C;
                p.r[18] = p.r[5];
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80115A6C => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80115BD8; return; }
                cur_pc = 0x80115A7C;
            }
            0x80115A7C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF250));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115A94 => {
                cyc += 7;
                p.r[17] = 0x00000001;
                p.r[2] = 0x0000004A;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000035;
                p.w16(p.r[16].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80115BDC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115ab0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115AB0 => {
                cyc += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80115ACC } else { 0x80115ABC };
            }
            0x80115ABC => {
                cyc += 4;
                p.r[2] = 0x00000043;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000045;
                cur_pc = 0x80115BD0;
            }
            0x80115ACC => {
                cyc += 4;
                p.r[2] = 0x00000034;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000033;
                cur_pc = 0x80115BD0;
            }
            0x80115ADC => {
                cyc += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80115AF8 } else { 0x80115AE8 };
            }
            0x80115AE8 => {
                cyc += 4;
                p.r[2] = 0x00000052;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000037;
                cur_pc = 0x80115BD0;
            }
            0x80115AF8 => {
                cyc += 4;
                p.r[2] = 0x0000003D;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x0000003B;
                cur_pc = 0x80115BD0;
            }
            0x80115B08 => {
                cyc += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80115B24 } else { 0x80115B14 };
            }
            0x80115B14 => {
                cyc += 4;
                p.r[2] = 0x00000056;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000031;
                cur_pc = 0x80115BD0;
            }
            0x80115B24 => {
                cyc += 4;
                p.r[2] = 0x00000057;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000058;
                cur_pc = 0x80115BD0;
            }
            0x80115B34 => {
                cyc += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000003B;
                cur_pc = if b_taken { 0x80115B50 } else { 0x80115B40 };
            }
            0x80115B40 => {
                cyc += 4;
                p.r[2] = 0x00000002;
                p.w32(p.r[16].wrapping_add(0x000005D0), 0u32);
                cur_pc = 0x80115BD0;
            }
            0x80115B50 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x0000003C;
                cur_pc = 0x80115BD0;
            }
            0x80115B5C => {
                cyc += 4;
                p.r[2] = p.r[18] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0x0000004F;
                cur_pc = if b_taken { 0x80115B78 } else { 0x80115B6C };
            }
            0x80115B6C => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000051;
                cur_pc = 0x80115BD0;
            }
            0x80115B78 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80115B94 } else { 0x80115B84 };
            }
            0x80115B84 => {
                cyc += 4;
                p.r[2] = 0x0000000B;
                p.w32(p.r[16].wrapping_add(0x000005D0), 0u32);
                cur_pc = 0x80115BD0;
            }
            0x80115B94 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[17] = 0x00000001;
                cur_pc = if b_taken { 0x80115BD8 } else { 0x80115B9C };
            }
            0x80115B9C => {
                cyc += 4;
                p.r[2] = 0x00000042;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000086;
                cur_pc = 0x80115BD0;
            }
            0x80115BAC => {
                cyc += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000002E;
                cur_pc = if b_taken { 0x80115BC4 } else { 0x80115BB8 };
            }
            0x80115BB8 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000009;
                cur_pc = 0x80115BD0;
            }
            0x80115BC4 => {
                cyc += 3;
                p.r[2] = 0x0000002F;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0x00000026;
                cur_pc = 0x80115BD0;
            }
            0x80115BD0 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[17] = 0x00000001;
                cur_pc = 0x80115BD8;
            }
            0x80115BD8 => {
                cyc += 1;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x80115BDC;
            }
            0x80115BDC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80115BEC } else { 0x80115BE4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115be4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80115BE4 => {
                cyc += 2;
                p.r[31] = 0x80115BEC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F6518; return;
            }
            0x80115BEC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115C08 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80187958;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x80115C2C;
            }
            0x80115C2C => {
                cyc += 2;
                p.r[31] = 0x80115C34;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80115C34 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x80115C40;
                p.w32(p.r[16], p.r[2]);
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x80115C40 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80115C2C } else { 0x80115C68 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80115C68 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80115C84 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = 0xFFFFFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187448;
                p.r[2] = 0xFFFFFD30;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[29], p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000058C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000590), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000594), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000598), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000059C), 0u32);
                p.w8(p.r[28].wrapping_add(0x00000584), 0u32 as u8);
                cur_pc = 0x80115CD8;
            }
            0x80115CD8 => {
                cyc += 18;
                p.w8(p.r[3].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000019), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[3], 0u32);
                p.w8(p.r[3].wrapping_add(0x0000001C), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001D), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001E), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001F), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x00000020), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x00000021), p.r[4] as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x80115CD8 } else { 0x80115D20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80115D20 => {
                cyc += 48;
                p.r[2] = 0x00000003;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D4C, p.r[2]);
                p.r[2] = 0x00000002;
                p.r[3] = 0x00000001;
                p.r[12] = 0x0000000B;
                p.r[15] = 0x0000000A;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D8B, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DC1, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DDC, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E00, p.r[2]);
                p.r[2] = 0x00000028;
                p.r[5] = 0x00000002;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D17, p.r[2]);
                p.r[2] = 0x0000002B;
                p.r[19] = 0x0000000C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D20, p.r[2]);
                p.r[2] = 0x0000002A;
                p.r[6] = 0x00000004;
                p.r[17] = 0x00000010;
                p.r[16] = 0x00000018;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D29, p.r[2]);
                p.r[2] = 0x00000004;
                p.r[20] = 0x00000003;
                p.r[21] = 0x00000011;
                p.r[14] = 0x00000019;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D32, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D3B, p.r[2]);
                p.r[2] = 0x00000007;
                p.r[13] = 0x00000013;
                p.r[18] = 0x00000012;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D44, p.r[2]);
                p.r[2] = 0x00000012;
                p.r[4] = 0x00000015;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D4D, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D56, p.r[2]);
                p.cycles = cyc; p.pc = 0x80115DE0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115de0(p: &mut Psx) {
    match p.pc {
            0x80115DE0 => {
                p.cycles += 296;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D5F, p.r[2]);
                p.r[2] = 0x00000024;
                p.r[8] = 0x00000009;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D19, 0, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D19, 8, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D19, 16, p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D22, 8, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D22, 16, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D22, 24, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D2B, 16, p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D2B, 24, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D2C, 0, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D34, 16, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D34, 24, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D35, 0, p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D3E, 8, p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D3E, 0, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D46, 0, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D47, 8, p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D4F, 0, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D4F, 8, p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D6A, 0, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D6A, 8, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D68, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D71, p.r[2]);
                p.r[2] = 0x00000023;
                p.r[9] = 0x00000016;
                p.r[11] = 0x0000000F;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D7A, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D83, p.r[2]);
                p.r[2] = 0x0000001E;
                p.r[10] = 0x0000001C;
                p.r[22] = 0x0000000D;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D8C, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D95, p.r[2]);
                p.r[2] = 0x00000010;
                p.r[7] = 0x0000001E;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61D9E, p.r[2]);
                p.r[2] = 0x0000000C;
                p.r[23] = 0x00000005;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D6A, 16, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D6B, 8, p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D73, 0, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D73, 8, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D73, 16, p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D74, 8, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7C, 0, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7C, 8, p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7C, 16, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7C, 24, p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7D, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D7D, 8, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D85, 8, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D85, 16, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D85, 24, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D86, 0, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D86, 8, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D8E, 16, p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61D8E, 24, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA0, 16, p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA0, 24, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA1, 0, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA1, 8, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA9, 0, p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA9, 8, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DA9, 24, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DAA, 0, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DA7, p.r[2]);
                p.r[2] = 0x00000038;
                p.r[6] = 0x0000001D;
                p.r[3] = 0x00000006;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DB0, p.r[2]);
                p.r[2] = 0x0000000B;
                p.r[5] = 0x0000001A;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DB9, p.r[2]);
                p.r[2] = 0x00000019;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DC2, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DCB, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DD4, p.r[2]);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DAA, 8, p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DB2, 0, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DB2, 24, p.r[23] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DB3, 0, p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DB3, 8, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DBB, 0, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DBB, 8, p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DBC, 0, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DBC, 8, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC4, 0, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC4, 8, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC4, 16, p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC4, 24, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC5, 0, p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DC5, 8, p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD6, 0, p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD6, 8, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD6, 16, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD6, 24, p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD7, 0, p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DD7, 8, p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DDF, 0, p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DDF, 8, p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DDF, 16, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DDF, 24, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DE0, 0, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DE0, 8, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DDD, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DE6, p.r[2]);
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DEF, p.r[2]);
                p.r[2] = 0x00000037;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61DF8, p.r[2]);
                p.r[2] = 0x0000003E;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E01, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E0A, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E13, p.r[2]);
                p.r[2] = 0x0000003F;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DF1, 8, p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DF1, 16, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DF1, 24, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DF2, 0, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DF2, 8, p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DFA, 0, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DFA, 8, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DFA, 16, p.r[23] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DFB, 0, p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61DFB, 8, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E03, 0, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E03, 8, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E03, 16, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E03, 24, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E04, 0, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E04, 8, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E15, 0, p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E15, 8, p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E15, 16, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E15, 24, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E16, 0, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E16, 8, p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1E, 0, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1E, 8, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1E, 16, p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1E, 24, p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1F, 0, p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E1F, 8, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E1C, p.r[2]);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E27, 0, p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E27, 8, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E27, 16, p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E27, 24, p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E28, 0, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x61E28, 8, p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61E25, p.r[2]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000000C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000008));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[16] = p.r32(p.r[29]);
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

