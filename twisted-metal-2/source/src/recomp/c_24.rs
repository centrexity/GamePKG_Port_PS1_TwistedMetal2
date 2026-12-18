// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FD044 {
        if v_pc >= 0x800FC024 && v_pc <= 0x800FC314 { f_800fc024(p); return; }
        if v_pc >= 0x800FC32C && v_pc <= 0x800FC634 { f_800fc32c(p); return; }
        if v_pc >= 0x800FC63C && v_pc <= 0x800FC8F4 { f_800fc63c(p); return; }
        if v_pc >= 0x800FC928 && v_pc <= 0x800FCAD4 { f_800fc928(p); return; }
        if v_pc >= 0x800FCADC && v_pc <= 0x800FCC8C { f_800fcadc(p); return; }
        if v_pc >= 0x800FCC94 && v_pc <= 0x800FCD84 { f_800fcc94(p); return; }
        if v_pc >= 0x800FCDA0 && v_pc <= 0x800FD03C { f_800fcda0(p); return; }
    } else {
        if v_pc >= 0x800FD044 && v_pc <= 0x800FD1A4 { f_800fd044(p); return; }
        if v_pc >= 0x800FD1B0 && v_pc <= 0x800FD474 { f_800fd1b0(p); return; }
        if v_pc >= 0x800FD480 && v_pc <= 0x800FD698 { f_800fd480(p); return; }
        if v_pc >= 0x800FD6A0 && v_pc <= 0x800FD888 { f_800fd6a0(p); return; }
        if v_pc >= 0x800FD948 && v_pc <= 0x800FDBC4 { f_800fd948(p); return; }
        if v_pc >= 0x800FDC20 && v_pc <= 0x800FDE18 { f_800fdc20(p); return; }
        if v_pc >= 0x800FDE24 && v_pc <= 0x800FDF3C { f_800fde24(p); return; }
        if v_pc >= 0x800FDF4C && v_pc <= 0x800FDFF4 { f_800fdf4c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fc024(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FC024 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B25)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                cur_pc = if b_taken { 0x800FC1A0 } else { 0x800FC03C };
            }
            0x800FC03C => {
                cyc += 18;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182348;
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
                p.r[31] = 0x800FC084;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC084 => {
                cyc += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000025;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x0000003F;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EBA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EBB)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC0D8;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC0D8 => {
                cyc += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EB8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EB9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EBC)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FC124;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC124 => {
                cyc += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EBE)) as u32;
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
                cur_pc = 0x800FC1A0;
            }
            0x800FC1A0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B27)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                cur_pc = if b_taken { 0x800FC314 } else { 0x800FC1B8 };
            }
            0x800FC1B8 => {
                cyc += 18;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80182388;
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
                p.r[31] = 0x800FC200;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC200 => {
                cyc += 20;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000023;
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ECA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ECB)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC250;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC250 => {
                cyc += 18;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EC8)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EC9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003ECC)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FC298;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC298 => {
                cyc += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003ECE)) as u32;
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
                cur_pc = 0x800FC314;
            }
            0x800FC314 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B26)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800FC490 } else { 0x800FC32C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc32c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FC32C => {
                cyc += 18;
                p.r[16] = p.r[20] << 5;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801823C8;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17];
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
                p.r[31] = 0x800FC374;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC374 => {
                cyc += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x0000004F;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EDA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EDB)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC3C8;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC3C8 => {
                cyc += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ED8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ED9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EDC)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800FC414;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC414 => {
                cyc += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EDE)) as u32;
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
                cur_pc = 0x800FC490;
            }
            0x800FC490 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800FC4F8 } else { 0x800FC4A8 };
            }
            0x800FC4A8 => {
                cyc += 4;
                p.r[17] = p.r[21];
                p.r[2] = 0x80180000;
                p.r[2] = 0x801837F8;
                p.r[19] = p.r[17].wrapping_add(p.r[2]);
                cur_pc = 0x800FC4B8;
            }
            0x800FC4B8 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[4] = p.r[18];
                p.r[2] = p.r[16] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 4;
                p.r[31] = 0x800FC4DC;
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC4DC => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FC4B8 } else { 0x800FC4F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FC4F8 => {
                cyc += 11;
                p.r[4] = p.r[18];
                p.r[2] = p.r[20] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[17] = p.r[2] << 4;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80183AF8;
                p.r[16] = p.r[17].wrapping_add(p.r[19]);
                p.r[31] = 0x800FC524;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC524 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x800FC530;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC530 => {
                cyc += 2;
                p.r[31] = 0x800FC538;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FC538 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FC55C } else { 0x800FC540 };
            }
            0x800FC540 => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCD0);
                p.r[31] = 0x800FC550;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC550 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCE8);
                cur_pc = 0x800FC564;
            }
            0x800FC55C => {
                cyc += 2;
                p.r[4] = p.r[18];
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCD0);
                cur_pc = 0x800FC564;
            }
            0x800FC564 => {
                cyc += 2;
                p.r[31] = 0x800FC56C;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC56C => {
                cyc += 10;
                p.r[4] = p.r[18];
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[20]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[20]);
                p.r[5] = p.r[5] << 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80183B18;
                p.r[31] = 0x800FC594;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FC594 => {
                cyc += 2;
                p.r[31] = 0x800FC59C;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x800FBDFC; return;
            }
            0x800FC59C => {
                cyc += 10;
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
            0x800FC5C4 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = 0x80180000;
                p.r[20] = 0x80183AF8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = 0x80180000;
                p.r[22] = 0x801837C8;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = 0x80180000;
                p.r[23] = 0x801837E0;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = 0x800FC60C;
            }
            0x800FC60C => {
                cyc += 8;
                p.r[8] = 0x00000005;
                p.r[2] = 0x00000028;
                p.w8(p.r[22].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[22].wrapping_add(0x00000007), p.r[2] as u8);
                p.w8(p.r[23].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[23].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800FC62C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FC62C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x800FC63C; return; }
                cur_pc = 0x800FC634;
            }
            0x800FC634 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FC640; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc63c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FC63C => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x800FC640;
            }
            0x800FC640 => {
                cyc += 2;
                p.r[31] = 0x800FC648;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC648 => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x800FC654;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC654 => {
                cyc += 15;
                p.r[30] = 0x80180000;
                p.r[30] = 0x801837F8;
                p.r[17] = p.r[21].wrapping_add(p.r[30]);
                p.r[16] = p.r[21];
                p.r[2] = 0x00000011;
                p.w8(p.r[22].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000026;
                p.w8(p.r[22].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[8] = 0x00000005;
                p.w8(p.r[22].wrapping_add(0x00000006), p.r[8] as u8);
                p.r[8] = 0x00000024;
                p.r[2] = 0x00000096;
                p.w8(p.r[23].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[23].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[23].wrapping_add(0x00000006), p.r[8] as u8);
                cur_pc = 0x800FC690;
            }
            0x800FC690 => {
                cyc += 9;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[16].wrapping_add(p.r[30]);
                p.r[8] = 0x00000003;
                p.r[19] = 0x00000040;
                p.w8(p.r[2].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[2].wrapping_add(0x00000007), p.r[19] as u8);
                p.r[31] = 0x800FC6B4;
                p.r[17] = p.r[17].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800FC6B4 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800FC690 } else { 0x800FC6C4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FC6C4 => {
                cyc += 19;
                p.r[2] = 0x00000003;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80183AF8;
                p.r[3] = 0x80183B08;
                p.r[16] = p.r[21].wrapping_add(p.r[3]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000007), p.r[19] as u8);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[19] as u8);
                p.r[8] = 0x00000024;
                p.r[2] = 0x00000096;
                p.w8(p.r[20].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[20].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000006), p.r[8] as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[8] as u8);
                p.r[31] = 0x800FC710;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FC710 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FC7D4 } else { 0x800FC718 };
            }
            0x800FC718 => {
                cyc += 2;
                p.r[31] = 0x800FC720;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FC720 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = 0x00000007;
                cur_pc = if b_taken { 0x800FC7D4 } else { 0x800FC72C };
            }
            0x800FC72C => {
                cyc += 42;
                p.r[8] = 0x80180000;
                p.r[8] = 0x801837C8;
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[3] = 0x00000014;
                p.r[4] = 0x00000050;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000041;
                p.r[8] = 0x80180000;
                p.r[8] = 0x801837E0;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[5] = 0x00000004;
                p.r[3] = 0x00000011;
                p.r[4] = 0x00000053;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000044;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.r[4] = 0x0000002A;
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = 0x0000002B;
                p.r[2] = 0x0000002E;
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800FC87C;
            }
            0x800FC7D4 => {
                cyc += 42;
                p.r[8] = 0x80180000;
                p.r[8] = 0x801837C8;
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[5] = 0x00000006;
                p.r[3] = 0x00000012;
                p.r[4] = 0x0000004F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x0000003F;
                p.r[8] = 0x80180000;
                p.r[8] = 0x801837E0;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[8] = 0x00000003;
                p.r[3] = 0x0000000F;
                p.r[4] = 0x00000052;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000042;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = 0x00000029;
                p.r[2] = 0x0000002D;
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x0000002B;
                p.r[2] = 0x00000028;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                cur_pc = 0x800FC87C;
            }
            0x800FC87C => {
                cyc += 9;
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = 0x80183B18;
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x0000001C;
                p.r[31] = 0x800FC8A0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x800FC8A0 => {
                cyc += 21;
                p.r[3] = 0x00140000;
                p.r[3] = 0x0014D555;
                p.r[2] = 0x00001F40;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B2C), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B30), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B28), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B34), 0u32);
                p.r[21] = p.r[21].wrapping_add(0x00000370);
                p.r[20] = p.r[20].wrapping_add(0x00000370);
                p.r[22] = p.r[22].wrapping_add(0x00000370);
                p.r[2] = if (p.r[21] as i32) < 1760 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000370);
                if b_taken { p.cycles = cyc; p.pc = 0x800FC60C; return; }
                cur_pc = 0x800FC8F4;
            }
            0x800FC8F4 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc928(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FC928 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[7];
                p.r[4] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r32(p.r[5]);
                p.r[19] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x800FC970;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x800FC970 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FC97C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800FC97C => {
                cyc += 19;
                p.op_mult(p.r[18], p.r[16]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[19], p.r[2]);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[22] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B30));
                p.r[9] = p.lo;
                p.r[2] = p.r[4].wrapping_sub(p.r[9]);
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800FC9CC } else { 0x800FC9C8 };
            }
            0x800FC9C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FC9C8); return;
            }
            0x800FC9CC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FC9E4 } else { 0x800FC9D8 };
            }
            0x800FC9D8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FC9E4 } else { 0x800FC9E0 };
            }
            0x800FC9E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FC9E0); return;
            }
            0x800FC9E4 => {
                cyc += 3;
                p.r[21] = p.lo;
                p.r[31] = 0x800FC9F0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800FC9F0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FC9FC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x800FC9FC => {
                cyc += 14;
                p.op_mult(p.r[18], p.r[16]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[19], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B30));
                p.r[9] = p.lo;
                p.r[2] = p.r[4].wrapping_add(p.r[9]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800FCA38 } else { 0x800FCA34 };
            }
            0x800FCA34 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FCA34); return;
            }
            0x800FCA38 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FCA50 } else { 0x800FCA44 };
            }
            0x800FCA44 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FCA50 } else { 0x800FCA4C };
            }
            0x800FCA4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FCA4C); return;
            }
            0x800FCA50 => {
                cyc += 5;
                p.r[16] = p.lo;
                p.r[2] = p.r[21].wrapping_add(0x00000024);
                p.r[2] = if p.r[2] < 0x00000048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000016);
                cur_pc = if b_taken { 0x800FCAC0 } else { 0x800FCA64 };
            }
            0x800FCA64 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x0000002C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FCA90 } else { 0x800FCA70 };
            }
            0x800FCA70 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCBAC; return; }
                cur_pc = 0x800FCA90;
            }
            0x800FCA90 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800FCAAC } else { 0x800FCA98 };
            }
            0x800FCA98 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B25), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCAAC => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B24), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCAC0 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCB00; return; }
                cur_pc = 0x800FCAC8;
            }
            0x800FCAC8 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[3] = p.r[21];
                cur_pc = if b_taken { 0x800FCAD4 } else { 0x800FCAD0 };
            }
            0x800FCAD0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800FCAD4;
            }
            0x800FCAD4 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16];
                p.cycles = cyc; p.pc = if b_taken { 0x800FCAE0 } else { 0x800FCADC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fcadc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FCADC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800FCAE0;
            }
            0x800FCAE0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800FCB00 } else { 0x800FCAEC };
            }
            0x800FCAEC => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B27), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCB00 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                cur_pc = if b_taken { 0x800FCB54 } else { 0x800FCB08 };
            }
            0x800FCB08 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[3] = p.r[21];
                cur_pc = if b_taken { 0x800FCB14 } else { 0x800FCB10 };
            }
            0x800FCB10 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800FCB14;
            }
            0x800FCB14 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x800FCB20 } else { 0x800FCB1C };
            }
            0x800FCB1C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800FCB20;
            }
            0x800FCB20 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 3;
                cur_pc = if b_taken { 0x800FCB54 } else { 0x800FCB2C };
            }
            0x800FCB2C => {
                cyc += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B26), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCB54 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[23] << 3;
                cur_pc = if b_taken { 0x800FCB84 } else { 0x800FCB5C };
            }
            0x800FCB5C => {
                cyc += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B25), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCB84 => {
                cyc += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B24), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x800FCF5C; return;
            }
            0x800FCBAC => {
                cyc += 2;
                p.r[31] = 0x800FCBB4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FCBB4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FCBDC } else { 0x800FCBBC };
            }
            0x800FCBBC => {
                cyc += 2;
                p.r[31] = 0x800FCBC4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FCBC4 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800FCBDC } else { 0x800FCBD0 };
            }
            0x800FCBD0 => {
                cyc += 3;
                p.r[21] = p.r[21].wrapping_add(0x0000002C);
                p.r[16] = p.r[16].wrapping_add(0x0000002B);
                cur_pc = 0x800FCBE4;
            }
            0x800FCBDC => {
                cyc += 2;
                p.r[21] = p.r[21].wrapping_add(0x0000002B);
                p.r[16] = p.r[16].wrapping_add(0x00000029);
                cur_pc = 0x800FCBE4;
            }
            0x800FCBE4 => {
                cyc += 36;
                p.r[3] = p.r[23] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[23]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[23]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003B28));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[2] = 0x80180000;
                p.r[2] = 0x801837F8;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r[21].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 1;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[5] = p.r[5] << 4;
                p.r[5] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[21];
                p.w16(p.r[7].wrapping_add(0x00000008), p.r[21] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000A), p.r[16] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000E), p.r[16] as u16);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0x00000070;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCE30; return; }
                cur_pc = 0x800FCC74;
            }
            0x800FCC74 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000030;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCCDC; return; }
                cur_pc = 0x800FCC7C;
            }
            0x800FCC7C => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 49 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCDA0; return; }
                cur_pc = 0x800FCC84;
            }
            0x800FCC84 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCCA4; return; }
                cur_pc = 0x800FCC8C;
            }
            0x800FCC8C => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x00000020;
                p.cycles = cyc; p.pc = if b_taken { 0x800FCD5C } else { 0x800FCC94 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fcc94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FCC94 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[3] = 0x000000FF;
                cur_pc = if b_taken { 0x800FCD84 } else { 0x800FCC9C };
            }
            0x800FCC9C => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCCA4 => {
                cyc += 3;
                p.r[2] = 0x00000050;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 81 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCDEC; return; }
                cur_pc = 0x800FCCB0;
            }
            0x800FCCB0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x800FCCC8 } else { 0x800FCCB8 };
            }
            0x800FCCB8 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0x00000097;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCDC8; return; }
                cur_pc = 0x800FCCC0;
            }
            0x800FCCC0 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCCC8 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x00000032;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCE10; return; }
                cur_pc = 0x800FCCD4;
            }
            0x800FCCD4 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCCDC => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 177 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCE9C; return; }
                cur_pc = 0x800FCCE8;
            }
            0x800FCCE8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x800FCD24 } else { 0x800FCCF0 };
            }
            0x800FCCF0 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 145 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCE58; return; }
                cur_pc = 0x800FCCF8;
            }
            0x800FCCF8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000080;
                cur_pc = if b_taken { 0x800FCD10 } else { 0x800FCD00 };
            }
            0x800FCD00 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x000000FF;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCF10; return; }
                cur_pc = 0x800FCD08;
            }
            0x800FCD08 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCD10 => {
                cyc += 3;
                p.r[2] = 0x000000A0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x0000004B;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCE78; return; }
                cur_pc = 0x800FCD1C;
            }
            0x800FCD1C => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCD24 => {
                cyc += 3;
                p.r[2] = 0x000000D0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 209 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FCEC4; return; }
                cur_pc = 0x800FCD30;
            }
            0x800FCD30 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C0;
                cur_pc = if b_taken { 0x800FCD48 } else { 0x800FCD38 };
            }
            0x800FCD38 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x000000FF;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCEA4; return; }
                cur_pc = 0x800FCD40;
            }
            0x800FCD40 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCD48 => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0x0000006B;
                if b_taken { p.cycles = cyc; p.pc = 0x800FCEEC; return; }
                cur_pc = 0x800FCD54;
            }
            0x800FCD54 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800FCF10; return;
            }
            0x800FCD5C => {
                cyc += 10;
                p.r[4] = 0x000000FF;
                p.r[3] = 0x0000007F;
                p.r[2] = 0x00000050;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x800FCF24; return;
            }
            0x800FCD84 => {
                cyc += 7;
                p.r[2] = 0x00000028;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[3] as u8);
                p.cycles = cyc; p.pc = 0x800FCEB4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fcda0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FCDA0 => {
                cyc += 10;
                p.r[4] = 0x00000033;
                p.r[3] = 0x000000A1;
                p.r[2] = 0x000000C9;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCDC8 => {
                cyc += 9;
                p.r[3] = 0x00000048;
                p.r[2] = 0x0000002D;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCDEC => {
                cyc += 9;
                p.r[2] = 0x000000C8;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[23] << 3;
                cur_pc = 0x800FCF2C;
            }
            0x800FCE10 => {
                cyc += 8;
                p.r[3] = 0x000000CD;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCE30 => {
                cyc += 10;
                p.r[4] = 0x000000FF;
                p.r[3] = 0x0000003F;
                p.r[2] = 0x0000009C;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCE58 => {
                cyc += 8;
                p.r[3] = 0x000000FF;
                p.r[2] = 0x00000055;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[3] as u8);
                cur_pc = 0x800FCEB4;
            }
            0x800FCE78 => {
                cyc += 9;
                p.r[3] = 0x000000FF;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[2] = p.r[23] << 3;
                cur_pc = 0x800FCF2C;
            }
            0x800FCE9C => {
                cyc += 2;
                p.r[2] = 0x0000007D;
                cur_pc = 0x800FCF10;
            }
            0x800FCEA4 => {
                cyc += 4;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                cur_pc = 0x800FCEB4;
            }
            0x800FCEB4 => {
                cyc += 4;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[23] << 3;
                cur_pc = 0x800FCF2C;
            }
            0x800FCEC4 => {
                cyc += 10;
                p.r[4] = 0x000000A0;
                p.r[3] = 0x00000020;
                p.r[2] = 0x000000F0;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCEEC => {
                cyc += 9;
                p.r[3] = 0x0000008E;
                p.r[2] = 0x00000023;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCF10 => {
                cyc += 5;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x800FCF24;
            }
            0x800FCF24 => {
                cyc += 2;
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = p.r[23] << 3;
                cur_pc = 0x800FCF2C;
            }
            0x800FCF2C => {
                cyc += 12;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003B28), p.r[3]);
                cur_pc = 0x800FCF5C;
            }
            0x800FCF5C => {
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
            0x800FCF8C => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A6C), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FCFA4 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A6C), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FCFCC => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A70), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FCFE4 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A70), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FD00C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = 0x0000050B;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[4] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x800FD090; return; }
                cur_pc = 0x800FD028;
            }
            0x800FD028 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 1292 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000050A;
                if b_taken { p.cycles = cyc; p.pc = 0x800FD044; return; }
                cur_pc = 0x800FD034;
            }
            0x800FD034 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FD060; return; }
                cur_pc = 0x800FD03C;
            }
            0x800FD03C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FD0B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd044(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FD044 => {
                cyc += 3;
                p.r[2] = 0x0000050C;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000050D;
                cur_pc = if b_taken { 0x800FD070 } else { 0x800FD050 };
            }
            0x800FD050 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                cur_pc = if b_taken { 0x800FD080 } else { 0x800FD058 };
            }
            0x800FD058 => {
                cyc += 2;
                cur_pc = 0x800FD0B8;
            }
            0x800FD060 => {
                cyc += 4;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183EA8;
                p.r[4] = p.r[17];
                cur_pc = 0x800FD09C;
            }
            0x800FD070 => {
                cyc += 4;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183EB8;
                p.r[4] = p.r[17];
                cur_pc = 0x800FD09C;
            }
            0x800FD080 => {
                cyc += 4;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183EC8;
                p.r[4] = p.r[17];
                cur_pc = 0x800FD09C;
            }
            0x800FD090 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183ED8;
                cur_pc = 0x800FD09C;
            }
            0x800FD09C => {
                cyc += 3;
                p.r[5] = p.r[16];
                p.r[31] = 0x800FD0A8;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FD0A8 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[16].wrapping_add(0x00000008);
                p.r[31] = 0x800FD0B8;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014E130; return;
            }
            0x800FD0B8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FD0D0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[5];
                p.r[4] = p.r[18];
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800FD0FC;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.cycles = cyc; p.pc = 0x800EC8A0; return;
            }
            0x800FD0FC => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FD530; return; }
                cur_pc = 0x800FD108;
            }
            0x800FD108 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FD530; return; }
                cur_pc = 0x800FD118;
            }
            0x800FD118 => {
                cyc += 5;
                p.r[16] = p.r32(p.r[3].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = p.r[3].wrapping_add(0x000004FC);
                if b_taken { p.cycles = cyc; p.pc = 0x800FD200; return; }
                cur_pc = 0x800FD12C;
            }
            0x800FD12C => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000024;
                p.r[6] = 0x00000096;
                p.r[31] = 0x800FD140;
                p.r[7] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x800FD140 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FD170 } else { 0x800FD158 };
            }
            0x800FD158 => {
                cyc += 2;
                p.r[31] = 0x800FD160;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FB878; return;
            }
            0x800FD160 => {
                cyc += 4;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000030;
                p.r[6] = 0x0000004F;
                p.cycles = cyc; p.pc = 0x800FD1B0; return;
            }
            0x800FD170 => {
                cyc += 2;
                p.r[31] = 0x800FD178;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FD178 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800FD19C } else { 0x800FD184 };
            }
            0x800FD184 => {
                cyc += 2;
                p.r[31] = 0x800FD18C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FB878; return;
            }
            0x800FD18C => {
                cyc += 4;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000030;
                p.r[6] = 0x0000001D;
                p.cycles = cyc; p.pc = 0x800FD1B0; return;
            }
            0x800FD19C => {
                cyc += 2;
                p.r[31] = 0x800FD1A4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FB878; return;
            }
            0x800FD1A4 => {
                cyc += 3;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000031;
                p.cycles = cyc; p.pc = 0x800FD1B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd1b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FD1B0 => {
                cyc += 18;
                p.r[7] = p.r[18] << 1;
                p.r[7] = p.r[7].wrapping_add(p.r[18]);
                p.r[7] = p.r[7] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80182408;
                p.r[7] = p.r[7].wrapping_add(p.r[3]);
                p.r[8] = p.r[18] << 2;
                p.r[8] = p.r[8].wrapping_add(p.r[18]);
                p.r[3] = p.r[8] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[3] = p.r[3] << 3;
                p.r[8] = 0x80180000;
                p.r[8] = 0x80182420;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800FD1F8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.cycles = cyc; p.pc = 0x80113A14; return;
            }
            0x800FD1F8 => {
                cyc += 2;
                p.r[31] = 0x800FD200;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x800FD200 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 4;
                cur_pc = if b_taken { 0x800FD298 } else { 0x800FD218 };
            }
            0x800FD218 => {
                cyc += 32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x8018295C;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x00000007;
                p.r[4] = 0x00000044;
                p.r[5] = 0x00000059;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x00000050;
                p.r[6] = 0x80182980;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x00000006;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000043;
                p.r[4] = 0x0000005A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000051;
                cur_pc = 0x800FD3A8;
            }
            0x800FD298 => {
                cyc += 2;
                p.r[31] = 0x800FD2A0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800FD2A0 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] << 4;
                cur_pc = if b_taken { 0x800FD32C } else { 0x800FD2AC };
            }
            0x800FD2AC => {
                cyc += 32;
                p.r[6] = 0x80180000;
                p.r[6] = 0x8018295C;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x00000007;
                p.r[4] = 0x00000012;
                p.r[5] = 0x00000059;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x0000001E;
                p.r[6] = 0x80182980;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x00000006;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000011;
                p.r[4] = 0x0000005A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x0000001F;
                cur_pc = 0x800FD3A8;
            }
            0x800FD32C => {
                cyc += 31;
                p.r[6] = 0x80180000;
                p.r[6] = 0x8018295C;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x00000007;
                p.r[4] = 0x00000026;
                p.r[5] = 0x00000059;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0x00000032;
                p.r[6] = 0x80182980;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0x00000006;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0x00000025;
                p.r[4] = 0x0000005A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0x00000033;
                cur_pc = 0x800FD3A8;
            }
            0x800FD3A8 => {
                cyc += 8;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800FD3CC } else { 0x800FD3C8 };
            }
            0x800FD3C8 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x0000003A), p.r[2] as u16);
                cur_pc = 0x800FD3CC;
            }
            0x800FD3CC => {
                cyc += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800FD400 } else { 0x800FD3FC };
            }
            0x800FD3FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FD3FC); return;
            }
            0x800FD400 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FD418 } else { 0x800FD40C };
            }
            0x800FD40C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FD418 } else { 0x800FD414 };
            }
            0x800FD414 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FD414); return;
            }
            0x800FD418 => {
                cyc += 3;
                p.r[17] = p.lo;
                p.r[31] = 0x800FD424;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FBDD4; return;
            }
            0x800FD424 => {
                cyc += 14;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[3] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[4] = ((p.r[9] as i32) >> 5) as u32;
                p.r[17] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800FD470 } else { 0x800FD45C };
            }
            0x800FD45C => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 83 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000052;
                cur_pc = if b_taken { 0x800FD474 } else { 0x800FD468 };
            }
            0x800FD468 => {
                cyc += 2;
                p.r[3] = p.r[17];
                cur_pc = 0x800FD474;
            }
            0x800FD470 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800FD474;
            }
            0x800FD474 => {
                cyc += 3;
                p.r[17] = p.r[3];
                let b_taken = p.r[17] == 0u32;
                p.r[2] = p.r[18] << 4;
                p.cycles = cyc; p.pc = if b_taken { 0x800FD4F0 } else { 0x800FD480 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd480(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FD480 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00002964)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r16(p.r[1].wrapping_add(0x00002974)) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8018295C;
                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[6] = p.r[6].wrapping_add(p.r[17]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000296C), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000297C), p.r[6] as u16);
                p.r[31] = 0x800FD4E4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FBD04; return;
            }
            0x800FD4E4 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x800FD4F0;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FD4F0 => {
                cyc += 12;
                p.r[4] = p.r[19];
                p.r[16] = p.r[18] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80182980;
                p.r[31] = 0x800FD520;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FD520 => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800FD530;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800FD530 => {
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
            0x800FD550 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000090), p.r[5]);
                p.w8(p.r[17].wrapping_add(0x0000014C), p.r[2] as u8);
                p.r[31] = 0x800FD57C;
                p.r[16] = p.r[6];
                p.cycles = cyc; p.pc = 0x800FD6C4; return;
            }
            0x800FD57C => {
                cyc += 3;
                p.r[16] = p.r[16] & 0xFF;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800FD59C } else { 0x800FD588 };
            }
            0x800FD588 => {
                cyc += 3;
                p.r[5] = p.r[17].wrapping_add(0x000007C8);
                p.r[31] = 0x800FD594;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FDCAC; return;
            }
            0x800FD594 => {
                cyc += 2;
                cur_pc = 0x800FD5C8;
            }
            0x800FD59C => {
                cyc += 9;
                p.r[2] = 0x00000002;
                p.w16(p.r[17].wrapping_add(0x000007D6), p.r[2] as u16);
                p.r[2] = 0x000003E8;
                p.w16(p.r[17].wrapping_add(0x000007F8), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x000007CE), 0u32 as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = 0x000000C0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800FD5C8 } else { 0x800FD5C0 };
            }
            0x800FD5C0 => {
                cyc += 2;
                p.r[31] = 0x800FD5C8;
                p.r[4] = p.r[17].wrapping_add(0x000007C8);
                p.cycles = cyc; p.pc = 0x8010EEA8; return;
            }
            0x800FD5C8 => {
                cyc += 2;
                p.r[31] = 0x800FD5D0;
                p.cycles = cyc; p.pc = 0x80109440; return;
            }
            0x800FD5D0 => {
                cyc += 2;
                p.r[31] = 0x800FD5D8;
                p.cycles = cyc; p.pc = 0x80108CF0; return;
            }
            0x800FD5D8 => {
                cyc += 2;
                p.r[31] = 0x800FD5E0;
                p.cycles = cyc; p.pc = 0x800D79C4; return;
            }
            0x800FD5E0 => {
                cyc += 2;
                p.r[31] = 0x800FD5E8;
                p.cycles = cyc; p.pc = 0x80112820; return;
            }
            0x800FD5E8 => {
                cyc += 8;
                p.r[4] = p.r[17];
                p.w8(p.r[17].wrapping_add(0x000007CC), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x000007FC), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x000000F2), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[17].wrapping_add(0x000000F4), 0u32);
                p.r[31] = 0x800FD608;
                p.r[18] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FF764; return;
            }
            0x800FD608 => {
                cyc += 7;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000002;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000000;
                p.w16(p.r[17].wrapping_add(0x000000C8), 0u32 as u16);
                p.r[31] = 0x800FD624;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800FD624 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[17].wrapping_add(0x0000008C), 0u32);
                p.r[31] = 0x800FD634;
                p.cycles = cyc; p.pc = 0x800EC938; return;
            }
            0x800FD634 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800FD648;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011D660; return;
            }
            0x800FD648 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FD654;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D6A4; return;
            }
            0x800FD654 => {
                cyc += 12;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000155), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000156), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000158), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000014D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000235), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800FD684;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800FD684 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800FD6A0; return; }
                cur_pc = 0x800FD690;
            }
            0x800FD690 => {
                cyc += 2;
                p.r[31] = 0x800FD698;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x800FD698 => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[18]);
                p.cycles = cyc; p.pc = 0x800FD6A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd6a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FD6A0 => {
                cyc += 2;
                p.r[31] = 0x800FD6A8;
                p.cycles = cyc; p.pc = 0x800FBB6C; return;
            }
            0x800FD6A8 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FD6C4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[4] = p.r[17].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800FD6E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800FDC20; return;
            }
            0x800FD6E8 => {
                cyc += 15;
                p.r[4] = p.r[17].wrapping_add(0x00000234);
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000094), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000095), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x000006E4), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006E6), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006E8), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x000006FC), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000700), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000708), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000070C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000710), 0u32);
                p.w32(p.r[17].wrapping_add(0x000001EC), p.r[2]);
                p.r[31] = 0x800FD724;
                p.cycles = cyc; p.pc = 0x800E4D54; return;
            }
            0x800FD724 => {
                cyc += 2;
                p.r[31] = 0x800FD72C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800FD72C => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0x00000009;
                cur_pc = if b_taken { 0x800FD740 } else { 0x800FD738 };
            }
            0x800FD738 => {
                cyc += 2;
                p.r[4] = 0x801B0000;
                p.r[4] = ((p.ram[0x6CAD5] >> 8) as i8 as i32) as u32;
                cur_pc = 0x800FD740;
            }
            0x800FD740 => {
                cyc += 2;
                p.r[31] = 0x800FD748;
                p.cycles = cyc; p.pc = 0x800F636C; return;
            }
            0x800FD748 => {
                cyc += 28;
                p.r[18] = p.r[2];
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[16] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[17].wrapping_add(0x000006FC), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[17].wrapping_add(0x00000700), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000018E)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[19] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[17].wrapping_add(0x00000704), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800FD804 } else { 0x800FD7B8 };
            }
            0x800FD7B8 => {
                cyc += 2;
                p.r[31] = 0x800FD7C0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800FD7C0 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800FD7E0 } else { 0x800FD7DC };
            }
            0x800FD7DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FD7DC); return;
            }
            0x800FD7E0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FD7F8 } else { 0x800FD7EC };
            }
            0x800FD7EC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FD7F8 } else { 0x800FD7F4 };
            }
            0x800FD7F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FD7F4); return;
            }
            0x800FD7F8 => {
                cyc += 3;
                p.r[3] = p.hi;
                p.r[4] = p.r[18] << 1;
                cur_pc = 0x800FD808;
            }
            0x800FD804 => {
                cyc += 1;
                p.r[4] = p.r[18] << 1;
                cur_pc = 0x800FD808;
            }
            0x800FD808 => {
                cyc += 29;
                p.r[4] = p.r[4].wrapping_add(p.r[18]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B1DF2;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                p.r[4] = p.r[6].wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x800FD880 } else { 0x800FD87C };
            }
            0x800FD87C => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x800FD880;
            }
            0x800FD880 => {
                cyc += 2;
                p.r[31] = 0x800FD888;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800FD888 => {
                cyc += 48;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162900;
                p.w32(p.r[17].wrapping_add(0x00000710), p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000006EC), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006EE), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006F0), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000720), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000724), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000728), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000714), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000718), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000071C), 0u32);
                p.r[2] = p.ram[0x58A40] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x0000072C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A40] >> 16;
                                p.w16(p.r[17].wrapping_add(0x0000072E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000730), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] >> 16;
                                p.w16(p.r[17].wrapping_add(0x00000732), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000734), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] >> 16;
                                p.w16(p.r[17].wrapping_add(0x00000736), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000738), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] >> 16;
                                p.w16(p.r[17].wrapping_add(0x0000073A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A44] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x0000073C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.cycles = cyc; p.pc = 0x800FD948; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd948(p: &mut Psx) {
    match p.pc {
            0x800FD948 => {
                p.cycles += 118;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A46];
                                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A47];
                                p.w32(p.r[17].wrapping_add(0x00000748), p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000076C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A40] >> 16;
                                p.w16(p.r[17].wrapping_add(0x0000076E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000770), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] >> 16;
                                p.w16(p.r[17].wrapping_add(0x00000772), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000774), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] >> 16;
                                p.w16(p.r[17].wrapping_add(0x00000776), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x00000778), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] >> 16;
                                p.w16(p.r[17].wrapping_add(0x0000077A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A44] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x0000077C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A45];
                                p.w32(p.r[17].wrapping_add(0x00000780), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A46];
                                p.w32(p.r[17].wrapping_add(0x00000784), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A47];
                                p.w32(p.r[17].wrapping_add(0x00000788), p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007A4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A40] >> 16;
                                p.w16(p.r[17].wrapping_add(0x000007A6), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x000007A8), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] >> 16;
                                p.w16(p.r[17].wrapping_add(0x000007AA), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x000007AC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] >> 16;
                                p.w16(p.r[17].wrapping_add(0x000007AE), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x000007B0), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] >> 16;
                                p.w16(p.r[17].wrapping_add(0x000007B2), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A44] & 0xFFFF;
                                p.w16(p.r[17].wrapping_add(0x000007B4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A45];
                                p.w32(p.r[17].wrapping_add(0x000007B8), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A46];
                                p.w32(p.r[17].wrapping_add(0x000007BC), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A47];
                                p.w32(p.r[17].wrapping_add(0x000007C0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[17].wrapping_add(0x0000078C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[17].wrapping_add(0x00000790), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[16] = p.r[17].wrapping_add(0x0000014C);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000064;
                p.w32(p.r[17].wrapping_add(0x00000794), p.r[2]);
                p.r[31] = 0x800FDB20;
                p.pc = 0x800FFECC; return;
            }
            0x800FDB20 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800FDB2C;
                p.r[4] = p.r[16];
                p.pc = 0x800FE15C; return;
            }
            0x800FDB2C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w16(p.r[17].wrapping_add(0x00000186), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                p.r[31] = 0x800FDB60;
                p.r[4] = p.r[16];
                p.pc = 0x800FF638; return;
            }
            0x800FDB60 => {
                p.cycles += 2;
                p.r[31] = 0x800FDB68;
                p.r[4] = p.r[16];
                p.pc = 0x800F34D4; return;
            }
            0x800FDB68 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[31] = 0x800FDB7C;
                p.pc = 0x800EFF34; return;
            }
            0x800FDB7C => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800FDB88;
                p.r[5] = p.r[2];
                p.pc = 0x800F3628; return;
            }
            0x800FDB88 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800FDB94;
                p.r[5] = p.r[19];
                p.pc = 0x800F3670; return;
            }
            0x800FDB94 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FDBA0;
                p.r[5] = 0x00000001;
                p.pc = 0x800F0944; return;
            }
            0x800FDBA0 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FDBAC;
                p.r[5] = 0x00000001;
                p.pc = 0x800DF84C; return;
            }
            0x800FDBAC => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FDBB8;
                p.r[5] = 0x00000001;
                p.pc = 0x800FDFC4; return;
            }
            0x800FDBB8 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800FDBC4;
                p.r[5] = 0x00000001;
                p.pc = 0x800EF48C; return;
            }
            0x800FDBC4 => {
                p.cycles += 23;
                p.w16(p.r[17].wrapping_add(0x000000C6), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800fdc20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FDC20 => {
                cyc += 35;
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000011), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000021), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000024), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000022), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000025), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000026), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000027), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FDCAC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[6] = p.r[6] & 0xFF;
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x800FDCD0 } else { 0x800FDCC4 };
            }
            0x800FDCC4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[3] = 0x00000000;
                cur_pc = 0x800FDCD8;
            }
            0x800FDCD0 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[3] = 0x00000000;
                cur_pc = 0x800FDCD8;
            }
            0x800FDCD8 => {
                cyc += 9;
                p.w8(p.r[16].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000034), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000036), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = p.r[3] << 16;
                cur_pc = 0x800FDCFC;
            }
            0x800FDCFC => {
                cyc += 10;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[3] = p.r[2];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 16;
                cur_pc = if b_taken { 0x800FDCFC } else { 0x800FDD24 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800FDD24 => {
                cyc += 21;
                p.r[2] = 0x00000002;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000000D), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0x00000063;
                p.w16(p.r[16].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x000000C8;
                p.w16(p.r[16].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = 0x0000006B;
                p.r[3] = 0x000003E8;
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0x00000080;
                p.w16(p.r[16].wrapping_add(0x00000030), p.r[3] as u16);
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEFC; return; }
                cur_pc = 0x800FDD78;
            }
            0x800FDD78 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 129 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x800FDE0C } else { 0x800FDD84 };
            }
            0x800FDD84 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEC4; return; }
                cur_pc = 0x800FDD8C;
            }
            0x800FDD8C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 65 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x800FDDD0 } else { 0x800FDD98 };
            }
            0x800FDD98 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000004B0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEA4; return; }
                cur_pc = 0x800FDDA0;
            }
            0x800FDDA0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x800FDDBC } else { 0x800FDDAC };
            }
            0x800FDDAC => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000168;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDE98; return; }
                cur_pc = 0x800FDDB4;
            }
            0x800FDDB4 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDDBC => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000044C;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEB0; return; }
                cur_pc = 0x800FDDC8;
            }
            0x800FDDC8 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDDD0 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEE4; return; }
                cur_pc = 0x800FDDDC;
            }
            0x800FDDDC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 97 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x800FDDF8 } else { 0x800FDDE8 };
            }
            0x800FDDE8 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000578;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDED0; return; }
                cur_pc = 0x800FDDF0;
            }
            0x800FDDF0 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDDF8 => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000640;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDEF0; return; }
                cur_pc = 0x800FDE04;
            }
            0x800FDE04 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDE0C => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[4] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FDF3C; return; }
                cur_pc = 0x800FDE18;
            }
            0x800FDE18 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 193 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                p.cycles = cyc; p.pc = if b_taken { 0x800FDE5C } else { 0x800FDE24 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fde24(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FDE24 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000168;
                cur_pc = if b_taken { 0x800FDF1C } else { 0x800FDE2C };
            }
            0x800FDE2C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 161 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x800FDE48 } else { 0x800FDE38 };
            }
            0x800FDE38 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                cur_pc = if b_taken { 0x800FDF10 } else { 0x800FDE40 };
            }
            0x800FDE40 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDE48 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                cur_pc = if b_taken { 0x800FDF30 } else { 0x800FDE54 };
            }
            0x800FDE54 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDE5C => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000168;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDF74; return; }
                cur_pc = 0x800FDE68;
            }
            0x800FDE68 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 225 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                cur_pc = if b_taken { 0x800FDE84 } else { 0x800FDE74 };
            }
            0x800FDE74 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000190;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDF5C; return; }
                cur_pc = 0x800FDE7C;
            }
            0x800FDE7C => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDE84 => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x000002BC;
                if b_taken { p.cycles = cyc; p.pc = 0x800FDF68; return; }
                cur_pc = 0x800FDE90;
            }
            0x800FDE90 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDE98 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDEA4 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDEB0 => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FDF84; return;
            }
            0x800FDEC4 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDED0 => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FDF84; return;
            }
            0x800FDEE4 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDEF0 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDEFC => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.cycles = cyc; p.pc = 0x800FDF84; return;
            }
            0x800FDF10 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDF1C => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FDF84; return;
            }
            0x800FDF30 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800FDF7C; return;
            }
            0x800FDF3C => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[3] as u16);
                p.r[31] = 0x800FDF4C;
                p.cycles = cyc; p.pc = 0x8010EEA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fdf4c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FDF4C => {
                cyc += 4;
                p.r[2] = 0x00000018;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000003;
                cur_pc = 0x800FDF84;
            }
            0x800FDF5C => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                cur_pc = 0x800FDF7C;
            }
            0x800FDF68 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                cur_pc = 0x800FDF7C;
            }
            0x800FDF74 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0x00000018;
                cur_pc = 0x800FDF7C;
            }
            0x800FDF7C => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000005;
                cur_pc = 0x800FDF84;
            }
            0x800FDF84 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x0000000B), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FDF9C } else { 0x800FDF98 };
            }
            0x800FDF98 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800FDF9C;
            }
            0x800FDF9C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800FDFB0 } else { 0x800FDFAC };
            }
            0x800FDFAC => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800FDFB0;
            }
            0x800FDFB0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FDFC4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800FDFF4 } else { 0x800FDFD8 };
            }
            0x800FDFD8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[16] = p.r[4].wrapping_add(0x0000014C);
                p.r[4] = p.r[2] << 16;
                p.r[31] = 0x800FDFEC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800FDFEC => {
                cyc += 2;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x800FE00C; return;
            }
            0x800FDFF4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x000004FC);
                p.r[4] = p.r[2] << 16;
                p.r[31] = 0x800FE008;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

