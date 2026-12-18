// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801033FC {
        if v_pc >= 0x8010202C && v_pc <= 0x80102298 { f_8010202c(p); return; }
        if v_pc >= 0x801022A8 && v_pc <= 0x80102594 { f_801022a8(p); return; }
        if v_pc >= 0x801025C0 && v_pc <= 0x801028B0 { f_801025c0(p); return; }
        if v_pc >= 0x801028B8 && v_pc <= 0x80102BAC { f_801028b8(p); return; }
        if v_pc >= 0x80102BD8 && v_pc <= 0x80102E14 { f_80102bd8(p); return; }
        if v_pc >= 0x80102E18 && v_pc <= 0x80103014 { f_80102e18(p); return; }
        if v_pc >= 0x80103018 && v_pc <= 0x801031BC { f_80103018(p); return; }
        if v_pc >= 0x801031D0 && v_pc <= 0x801033F0 { f_801031d0(p); return; }
    } else {
        if v_pc >= 0x801033FC && v_pc <= 0x8010353C { f_801033fc(p); return; }
        if v_pc >= 0x80103560 && v_pc <= 0x801037B8 { f_80103560(p); return; }
        if v_pc >= 0x801037C4 && v_pc <= 0x801039A0 { f_801037c4(p); return; }
        if v_pc >= 0x801039B4 && v_pc <= 0x80103ADC { f_801039b4(p); return; }
        if v_pc >= 0x80103AF0 && v_pc <= 0x80103C54 { f_80103af0(p); return; }
        if v_pc >= 0x80103C5C && v_pc <= 0x80103DC0 { f_80103c5c(p); return; }
        if v_pc >= 0x80103DE0 && v_pc <= 0x80103F90 { f_80103de0(p); return; }
        if v_pc >= 0x80103F9C && v_pc <= 0x80103FF4 { f_80103f9c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010202c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010202C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000005E;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102044;
                p.cycles = cyc; p.pc = 0x80101F7C; return;
            }
            0x80102044 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF044;
                p.r[31] = 0x8010205C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010205C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x801020D0 } else { 0x8010207C };
            }
            0x8010207C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010207C } else { 0x801020C8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801020C8 => {
                cyc += 2;
                cur_pc = 0x801020FC;
            }
            0x801020D0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801020D0 } else { 0x801020FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801020FC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010210C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010211C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x8010211C => {
                cyc += 39;
                p.r[2] = 0x0000000B;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x0000000D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x0000001F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000024;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x0000003A;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x0000003E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000048;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x0000005B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[2] = 0x00000060;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 0, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801021B8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000076;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801021D0;
                p.cycles = cyc; p.pc = 0x8010210C; return;
            }
            0x801021D0 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF058;
                p.r[31] = 0x801021E8;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801021E8 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x8010225C } else { 0x80102208 };
            }
            0x80102208 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102208 } else { 0x80102254 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102254 => {
                cyc += 2;
                cur_pc = 0x80102288;
            }
            0x8010225C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010225C } else { 0x80102288 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102288 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102298 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801022A8;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801022a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801022A8 => {
                cyc += 49;
                p.r[2] = 0x0000000E;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000016;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000024;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x00000031;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[2] = 0x00000035;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 0, p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 16, p.r[2] as u16);
                p.r[2] = 0x00000017;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 0, p.r[2] as u16);
                p.r[2] = 0x00000030;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010236C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000008C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102384;
                p.cycles = cyc; p.pc = 0x80102298; return;
            }
            0x80102384 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF06C;
                p.r[31] = 0x8010239C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010239C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80102410 } else { 0x801023BC };
            }
            0x801023BC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801023BC } else { 0x80102408 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102408 => {
                cyc += 2;
                cur_pc = 0x8010243C;
            }
            0x80102410 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102410 } else { 0x8010243C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010243C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010244C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010245C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x8010245C => {
                cyc += 37;
                p.r[2] = 0x0000000A;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000025;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x0000002D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x0000003F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000043;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000048;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x0000004E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801024F0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000065;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102508;
                p.cycles = cyc; p.pc = 0x8010244C; return;
            }
            0x80102508 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF080;
                p.r[31] = 0x80102520;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80102520 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80102594 } else { 0x80102540 };
            }
            0x80102540 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102540 } else { 0x8010258C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010258C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801025C0; return;
            }
            0x80102594 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                if !b_taken { p.cycles = cyc; p.pc = 0x801025C0; return; }
                cur_pc = 0x80102594;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801025c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801025C0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801025D0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801025E0;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x801025E0 => {
                cyc += 48;
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000013;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000015;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[2] = 0x00000022;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 0, p.r[2] as u16);
                p.r[2] = 0x0000002B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 16, p.r[2] as u16);
                p.r[2] = 0x0000002D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 0, p.r[2] as u16);
                p.r[2] = 0x0000002E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 16, p.r[2] as u16);
                p.r[2] = 0x0000002F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD1, 0, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x801026A0;
            }
            0x801026A0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801026AC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000003A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801026C4;
                p.cycles = cyc; p.pc = 0x801025D0; return;
            }
            0x801026C4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF094;
                p.r[31] = 0x801026DC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801026DC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80102750 } else { 0x801026FC };
            }
            0x801026FC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801026FC } else { 0x80102748 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102748 => {
                cyc += 2;
                cur_pc = 0x8010277C;
            }
            0x80102750 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102750 } else { 0x8010277C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010277C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010278C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010279C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x8010279C => {
                cyc += 30;
                p.r[2] = 0x00000008;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102814 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x8010282C;
                p.cycles = cyc; p.pc = 0x8010278C; return;
            }
            0x8010282C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0A4;
                p.r[31] = 0x80102844;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80102844 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                if b_taken { p.cycles = cyc; p.pc = 0x801028B8; return; }
                cur_pc = 0x80102864;
            }
            0x80102864 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102864 } else { 0x801028B0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801028B0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801028E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801028b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801028B8 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801028B8 } else { 0x801028E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801028E4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801028F4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80102904;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80102904 => {
                cyc += 36;
                p.r[2] = 0x0000000A;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102994 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801029AC;
                p.cycles = cyc; p.pc = 0x801028F4; return;
            }
            0x801029AC => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0B8;
                p.r[31] = 0x801029C4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801029C4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80102A38 } else { 0x801029E4 };
            }
            0x801029E4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801029E4 } else { 0x80102A30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102A30 => {
                cyc += 2;
                cur_pc = 0x80102A64;
            }
            0x80102A38 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102A38 } else { 0x80102A64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102A64 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102A74 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80102A84;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80102A84 => {
                cyc += 33;
                p.r[2] = 0x00000009;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102B08 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000009;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102B20;
                p.cycles = cyc; p.pc = 0x80102A74; return;
            }
            0x80102B20 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0C8;
                p.r[31] = 0x80102B38;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80102B38 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80102BAC } else { 0x80102B58 };
            }
            0x80102B58 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80102B58 } else { 0x80102BA4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80102BA4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80102BD8; return;
            }
            0x80102BAC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                if !b_taken { p.cycles = cyc; p.pc = 0x80102BD8; return; }
                cur_pc = 0x80102BAC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102bd8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80102BD8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102BE8 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80102C04;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80102C04 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80102C7C } else { 0x80102C1C };
            }
            0x80102C1C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF0DC));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102C34 => {
                cyc += 6;
                p.r[5] = 0x80160000;
                p.r[5] = 0x80162920;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180ADC;
                p.r[31] = 0x80102C4C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D388; return;
            }
            0x80102C4C => {
                cyc += 2;
                p.r[31] = 0x80102C54;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80102CC4; return;
            }
            0x80102C54 => {
                cyc += 2;
                cur_pc = 0x80102C7C;
            }
            0x80102C5C => {
                cyc += 6;
                p.r[5] = 0x80160000;
                p.r[5] = 0x80162920;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180ADC;
                p.r[31] = 0x80102C74;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D388; return;
            }
            0x80102C74 => {
                cyc += 2;
                p.r[31] = 0x80102C7C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8010353C; return;
            }
            0x80102C7C => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16]) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80102C90;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801564D8; return;
            }
            0x80102C90 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16]) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80102CA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156528; return;
            }
            0x80102CA4 => {
                cyc += 2;
                p.r[31] = 0x80102CAC;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x80102CAC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80102CC4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF40);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[16]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] != p.r[2];
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x80102D54 } else { 0x80102CF4 };
            }
            0x80102CF4 => {
                cyc += 2;
                p.r[31] = 0x80102CFC;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x80102CFC => {
                cyc += 22;
                p.r[4] = p.r[2];
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000748));
                                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000074C));
                                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000750));
                                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000744));
                p.r[20] = p.r[4].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[19] = p.r8(p.r[4].wrapping_add(0x0000008B)) as u32;
                p.cycles = cyc; p.pc = 0x80102E18; return;
            }
            0x80102D54 => {
                cyc += 22;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000708));
                                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000070C));
                                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[17].wrapping_add(0x0000009C);
                cur_pc = if b_taken { 0x80102DCC } else { 0x80102DAC };
            }
            0x80102DAC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000062;
                cur_pc = if b_taken { 0x80102DD0 } else { 0x80102DBC };
            }
            0x80102DBC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80102DE0 } else { 0x80102DCC };
            }
            0x80102DCC => {
                cyc += 1;
                p.r[2] = 0x00000062;
                cur_pc = 0x80102DD0;
            }
            0x80102DD0 => {
                cyc += 4;
                p.w16(p.r[28].wrapping_add(0x00000110), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[19] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80102E18; return;
            }
            0x80102DE0 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000110)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x00000110), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80102E18; return; }
                cur_pc = 0x80102E04;
            }
            0x80102E04 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80102E18; return; }
                cur_pc = 0x80102E14;
            }
            0x80102E14 => {
                cyc += 1;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                p.cycles = cyc; p.pc = 0x80102E18; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102e18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80102E18 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC5, p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC6, p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FC7, p.r[2]);
                let b_taken = p.r[19] != 0u32;
                p.r[4] = 0x55550000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010306C; return; }
                cur_pc = 0x80102E44;
            }
            0x80102E44 => {
                cyc += 16;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[4] = p.r[4] | 0x5556;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000003C)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000060);
                p.r[5] = p.r[16];
                p.w16(p.r[29].wrapping_add(0x00000022), 0u32 as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_sub(p.r[3]);
                p.r[31] = 0x80102E84;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80102E84 => {
                cyc += 2;
                p.r[31] = 0x80102E8C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80102E8C => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80102F94 } else { 0x80102E9C };
            }
            0x80102E9C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80102EB4 } else { 0x80102EA4 };
            }
            0x80102EA4 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80102EC8 } else { 0x80102EAC };
            }
            0x80102EAC => {
                cyc += 2;
                cur_pc = 0x80102FAC;
            }
            0x80102EB4 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80102FA0 } else { 0x80102EC0 };
            }
            0x80102EC0 => {
                cyc += 2;
                cur_pc = 0x80102FAC;
            }
            0x80102EC8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80102EE8 } else { 0x80102ED8 };
            }
            0x80102ED8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80102F74 } else { 0x80102EE8 };
            }
            0x80102EE8 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.w32(p.r[29].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000004C));
                                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80102F6C } else { 0x80102F1C };
            }
            0x80102F1C => {
                cyc += 2;
                p.r[31] = 0x80102F24;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x80102F24 => {
                cyc += 18;
                p.r[4] = p.r[2];
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000054C)) as u32;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000053E)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000542)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[4]);
                p.r[4] = p.r[16];
                cur_pc = 0x80102F6C;
            }
            0x80102F6C => {
                cyc += 2;
                p.r[5] = p.r[29].wrapping_add(0x00000050);
                cur_pc = 0x80102FA4;
            }
            0x80102F74 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80102F8C } else { 0x80102F84 };
            }
            0x80102F84 => {
                cyc += 2;
                p.r[5] = p.r[17].wrapping_add(0x00000050);
                cur_pc = 0x80102FA4;
            }
            0x80102F8C => {
                cyc += 2;
                p.r[5] = p.r[17].wrapping_add(0x0000005C);
                cur_pc = 0x80102FA4;
            }
            0x80102F94 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[5] = p.r[17].wrapping_add(0x00000068);
                cur_pc = 0x80102FA4;
            }
            0x80102FA0 => {
                cyc += 1;
                p.r[5] = p.r[17].wrapping_add(0x00000074);
                cur_pc = 0x80102FA4;
            }
            0x80102FA4 => {
                cyc += 2;
                p.r[31] = 0x80102FAC;
                p.r[6] = p.r[17].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80102FAC => {
                cyc += 19;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8010306C; return; }
                cur_pc = 0x80102FF8;
            }
            0x80102FF8 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000072C);
                if b_taken { p.cycles = cyc; p.pc = 0x80103018; return; }
                cur_pc = 0x80103014;
            }
            0x80103014 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.cycles = cyc; p.pc = 0x80103018; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103018(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103018 => {
                cyc += 6;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80103030;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80103030 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x8010306C;
            }
            0x8010306C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801030B0 } else { 0x8010307C };
            }
            0x8010307C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801030B0 } else { 0x8010308C };
            }
            0x8010308C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801030B0 } else { 0x801030A4 };
            }
            0x801030A4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x801030B0;
            }
            0x801030B0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000005A;
                cur_pc = if b_taken { 0x80103168 } else { 0x801030C0 };
            }
            0x801030C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A2)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000028;
                cur_pc = if b_taken { 0x80103154 } else { 0x801030D0 };
            }
            0x801030D0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006DC)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x000001B0)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801030EC } else { 0x801030E8 };
            }
            0x801030E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801030EC;
            }
            0x801030EC => {
                cyc += 8;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80103110 } else { 0x8010310C };
            }
            0x8010310C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010310C); return;
            }
            0x80103110 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80103128 } else { 0x8010311C };
            }
            0x8010311C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x80103128 } else { 0x80103124 };
            }
            0x80103124 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80103124); return;
            }
            0x80103128 => {
                cyc += 6;
                p.r[3] = p.lo;
                p.r[2] = 0x00000046;
                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[5] as i32) < 99 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[5] as i32) < 40 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80103148 } else { 0x80103140 };
            }
            0x80103140 => {
                cyc += 2;
                p.r[5] = 0x00000062;
                cur_pc = 0x80103154;
            }
            0x80103148 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103154 } else { 0x80103150 };
            }
            0x80103150 => {
                cyc += 1;
                p.r[5] = 0x00000028;
                cur_pc = 0x80103154;
            }
            0x80103154 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0x0000005F;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103168;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80103840; return;
            }
            0x80103168 => {
                cyc += 7;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x80103184;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80103840; return;
            }
            0x80103184 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x801031A0;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80103840; return;
            }
            0x801031A0 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x801031BC;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80103840; return;
            }
            0x801031BC => {
                cyc += 5;
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = p.r[17].wrapping_add(0x0000072C);
                p.cycles = cyc; p.pc = if b_taken { 0x801032B4 } else { 0x801031D0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801031d0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801031D0 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r[18];
                p.r[16] = p.r[29].wrapping_add(0x00000080);
                p.r[5] = p.r[16];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80103218;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80140984; return;
            }
            0x80103218 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010322C;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010322C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < -40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801032A0 } else { 0x80103240 };
            }
            0x80103240 => {
                cyc += 9;
                p.r[4] = p.r[18];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r[16];
                p.r[2] = 0xFFFFFFD8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[31] = 0x80103264;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80103264 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x801032A0;
            }
            0x801032A0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000084));
                p.r[5] = 0x00000028;
                p.r[31] = 0x801032B0;
                p.r[6] = 0x00000062;
                p.cycles = cyc; p.pc = 0x80103840; return;
            }
            0x801032B0 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x00000084), p.r[2]);
                cur_pc = 0x801032B4;
            }
            0x801032B4 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000072C);
                p.r[5] = p.r[17].wrapping_add(0x00000080);
                p.r[31] = 0x801032C4;
                p.r[6] = p.r[17].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x801032C4 => {
                cyc += 36;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[7] = p.lo;
                p.r[31] = 0x80103354;
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x80103354 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2];
                cur_pc = if b_taken { 0x8010336C } else { 0x80103364 };
            }
            0x80103364 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x8010336C;
            }
            0x8010336C => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80103378 } else { 0x80103374 };
            }
            0x80103374 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x80103378;
            }
            0x80103378 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x80103388;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80103388 => {
                cyc += 2;
                p.r[31] = 0x80103390;
                p.w16(p.r[29].wrapping_add(0x000000A0), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80103390 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80103448; return; }
                cur_pc = 0x801033A0;
            }
            0x801033A0 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801033BC } else { 0x801033AC };
            }
            0x801033AC => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801033D0 } else { 0x801033B4 };
            }
            0x801033B4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80103478; return;
            }
            0x801033BC => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80103460; return; }
                cur_pc = 0x801033C8;
            }
            0x801033C8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80103478; return;
            }
            0x801033D0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801033F0 } else { 0x801033E0 };
            }
            0x801033E0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80103408; return; }
                cur_pc = 0x801033F0;
            }
            0x801033F0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x801033FC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801033fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801033FC => {
                cyc += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF61);
                cur_pc = 0x80103474;
            }
            0x80103408 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80103430 } else { 0x80103418 };
            }
            0x80103418 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80103424;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80103424 => {
                cyc += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF34);
                cur_pc = 0x80103474;
            }
            0x80103430 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8010343C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010343C => {
                cyc += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF1D);
                cur_pc = 0x80103474;
            }
            0x80103448 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80103454;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80103454 => {
                cyc += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF3F);
                cur_pc = 0x80103474;
            }
            0x80103460 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8010346C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010346C => {
                cyc += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF9A);
                cur_pc = 0x80103474;
            }
            0x80103474 => {
                cyc += 1;
                p.w16(p.r[29].wrapping_add(0x000000A2), p.r[2] as u16);
                cur_pc = 0x80103478;
            }
            0x80103478 => {
                cyc += 2;
                p.r[31] = 0x80103480;
                p.r[4] = p.r[29].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x80103480 => {
                cyc += 2;
                p.r[31] = 0x80103488;
                p.r[4] = p.r[29].wrapping_add(0x000000A2);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x80103488 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                p.r[6] = 0x00000046;
                cur_pc = if b_taken { 0x801034E0 } else { 0x80103490 };
            }
            0x80103490 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801034B0 } else { 0x801034A0 };
            }
            0x801034A0 => {
                cyc += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[6] = 0x00000050;
                cur_pc = 0x801034BC;
            }
            0x801034B0 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[6] = 0x00000062;
                cur_pc = 0x801034BC;
            }
            0x801034BC => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801034C8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801037A8; return;
            }
            0x801034C8 => {
                cyc += 6;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A0)) as i16 as i32) as u32;
                p.r[6] = 0x0000005A;
                cur_pc = 0x80103508;
            }
            0x801034E0 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801034F4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801037A8; return;
            }
            0x801034F4 => {
                cyc += 5;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A0)) as i16 as i32) as u32;
                p.r[6] = 0x00000028;
                cur_pc = 0x80103508;
            }
            0x80103508 => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103514;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801037A8; return;
            }
            0x80103514 => {
                cyc += 10;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[29] = p.r[29].wrapping_add(0x000000C0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010353C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000010C));
                p.r[2] = 0x00000005;
                let b_taken = p.r[3] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x801035BC } else { 0x80103560 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103560(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103560 => {
                cyc += 2;
                p.r[31] = 0x80103568;
                p.cycles = cyc; p.pc = 0x8011D128; return;
            }
            0x80103568 => {
                cyc += 21;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000748));
                                p.w16(p.r[29].wrapping_add(0x00000020), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000074C));
                                p.w16(p.r[29].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000750));
                                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000744));
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000008B)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000072C);
                cur_pc = 0x8010360C;
            }
            0x801035BC => {
                cyc += 20;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000708));
                                p.w16(p.r[29].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000070C));
                                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[29].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000BB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000072C);
                cur_pc = 0x8010360C;
            }
            0x8010360C => {
                cyc += 4;
                p.r[5] = 0x80160000;
                p.r[5] = 0x80162920;
                p.r[31] = 0x8010361C;
                p.r[6] = p.r[16].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010361C => {
                cyc += 36;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x801036AC;
                p.r[4] = p.r[4].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x801036AC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2];
                cur_pc = if b_taken { 0x801036C4 } else { 0x801036BC };
            }
            0x801036BC => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x801036C4;
            }
            0x801036C4 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x801036D0 } else { 0x801036CC };
            }
            0x801036CC => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x801036D0;
            }
            0x801036D0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x801036E0;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801036E0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r[17];
                p.r[31] = 0x801036F0;
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801036F0 => {
                cyc += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x80103700;
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x80103700 => {
                cyc += 2;
                p.r[31] = 0x80103708;
                p.r[4] = p.r[29].wrapping_add(0x0000003A);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x80103708 => {
                cyc += 8;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000038)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010372C } else { 0x80103728 };
            }
            0x80103728 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010372C;
            }
            0x8010372C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80103750 } else { 0x80103738 };
            }
            0x80103738 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000003A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                cur_pc = 0x80103788;
            }
            0x80103750 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000003A)) as i16 as i32) as u32;
                p.r[6] = 0x00000050;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103768;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801037A8; return;
            }
            0x80103768 => {
                cyc += 7;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000038)) as i16 as i32) as u32;
                p.r[6] = 0x00000050;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103784;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801037A8; return;
            }
            0x80103784 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                cur_pc = 0x80103788;
            }
            0x80103788 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801037A0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801037A8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = if (p.r[4] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x801037CC; return; }
                cur_pc = 0x801037B8;
            }
            0x801037B8 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x801037D0 } else { 0x801037C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801037c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801037C4 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF000);
                cur_pc = 0x801037E8;
            }
            0x801037CC => {
                cyc += 1;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                cur_pc = 0x801037D0;
            }
            0x801037D0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[4], p.r[6]);
                cur_pc = if b_taken { 0x801037EC } else { 0x801037D8 };
            }
            0x801037D8 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801037EC } else { 0x801037E4 };
            }
            0x801037E4 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00001000);
                cur_pc = 0x801037E8;
            }
            0x801037E8 => {
                cyc += 1;
                p.op_mult(p.r[4], p.r[6]);
                cur_pc = 0x801037EC;
            }
            0x801037EC => {
                cyc += 16;
                p.r[3] = p.lo;
                p.r[2] = 0x00000064;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[2] = 0x51EB851F;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010382C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x8010382C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80103840 => {
                cyc += 16;
                p.op_mult(p.r[4], p.r[6]);
                p.r[7] = p.lo;
                p.r[2] = 0x00000064;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = 0x51EB0000;
                p.r[9] = p.lo;
                p.r[3] = 0x51EB851F;
                p.r[2] = p.r[7].wrapping_add(p.r[9]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80103884 } else { 0x80103880 };
            }
            0x80103880 => {
                cyc += 1;
                p.r[2] = p.r[5];
                cur_pc = 0x80103884;
            }
            0x80103884 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010388C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x801038D4 } else { 0x801038BC };
            }
            0x801038BC => {
                cyc += 2;
                p.r[31] = 0x801038C4;
                p.r[21] = p.r[17].wrapping_add(0x000000D0);
                p.cycles = cyc; p.pc = 0x80103C08; return;
            }
            0x801038C4 => {
                cyc += 4;
                p.r[5] = p.r[17].wrapping_add(0x000007C8);
                p.r[18] = p.r[17].wrapping_add(0x0000009C);
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                cur_pc = 0x801038EC;
            }
            0x801038D4 => {
                cyc += 2;
                p.r[31] = 0x801038DC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80103CA0; return;
            }
            0x801038DC => {
                cyc += 4;
                p.r[5] = p.r[17].wrapping_add(0x00000808);
                p.r[21] = p.r[17].wrapping_add(0x00000044);
                p.r[18] = p.r[17].wrapping_add(0x0000006C);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                cur_pc = 0x801038EC;
            }
            0x801038EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x80103904 } else { 0x801038FC };
            }
            0x801038FC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80103938 } else { 0x80103904 };
            }
            0x80103904 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[3] = p.r[5];
                cur_pc = 0x80103910;
            }
            0x80103910 => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[6] as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80103910 } else { 0x80103924 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80103924 => {
                cyc += 5;
                p.r[2] = 0x000003DE;
                p.w16(p.r[5].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = 0x000003E8;
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[2] as u16);
                cur_pc = 0x80103938;
            }
            0x80103938 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000002E)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000002E), p.r[3] as u16);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801039E8; return; }
                cur_pc = 0x80103968;
            }
            0x80103968 => {
                cyc += 14;
                p.w16(p.r[5].wrapping_add(0x0000002E), 0u32 as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000B)) as u32;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801039B4; return; }
                cur_pc = 0x801039A0;
            }
            0x801039A0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801039B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801039b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801039B4 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801039E8 } else { 0x801039D0 };
            }
            0x801039D0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801039E8 } else { 0x801039E4 };
            }
            0x801039E4 => {
                cyc += 1;
                p.w8(p.r[5].wrapping_add(0x0000000D), 0u32 as u8);
                cur_pc = 0x801039E8;
            }
            0x801039E8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000030)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1001 { 1 } else { 0 };
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80103A18 } else { 0x80103A0C };
            }
            0x80103A0C => {
                cyc += 3;
                p.r[2] = 0x000003E8;
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[4] = p.r[17];
                cur_pc = 0x80103A18;
            }
            0x80103A18 => {
                cyc += 3;
                p.r[16] = p.r[20] & 0xFF;
                p.r[31] = 0x80103A24;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80103FB8; return;
            }
            0x80103A24 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80103A30;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801046FC; return;
            }
            0x80103A30 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80103B24; return; }
                cur_pc = 0x80103A40;
            }
            0x80103A40 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80103B24; return; }
                cur_pc = 0x80103A50;
            }
            0x80103A50 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80103B24; return; }
                cur_pc = 0x80103A60;
            }
            0x80103A60 => {
                cyc += 2;
                p.r[31] = 0x80103A68;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80103A68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80103A80 } else { 0x80103A70 };
            }
            0x80103A70 => {
                cyc += 2;
                p.r[31] = 0x80103A78;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80103A78 => {
                cyc += 2;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = 0x80103A8C;
            }
            0x80103A80 => {
                cyc += 2;
                p.r[31] = 0x80103A88;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80103A88 => {
                cyc += 1;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = 0x80103A8C;
            }
            0x80103A8C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000009;
                cur_pc = if b_taken { 0x80103ABC } else { 0x80103A94 };
            }
            0x80103A94 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000063;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80103AB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D3244; return;
            }
            0x80103AB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80103BC0; return;
            }
            0x80103ABC => {
                cyc += 2;
                p.r[31] = 0x80103AC4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80103AC4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80103AF0; return; }
                cur_pc = 0x80103ACC;
            }
            0x80103ACC => {
                cyc += 2;
                p.r[31] = 0x80103AD4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80103AD4 => {
                cyc += 2;
                p.r[31] = 0x80103ADC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80103ADC => {
                cyc += 5;
                p.r[4] = 0x00000009;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x80103B08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103af0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103AF0 => {
                cyc += 2;
                p.r[31] = 0x80103AF8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80103AF8 => {
                cyc += 4;
                p.r[4] = 0x00000009;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x80103B08;
            }
            0x80103B08 => {
                cyc += 5;
                p.r[7] = 0x00000063;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[31] = 0x80103B1C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x800D32BC; return;
            }
            0x80103B1C => {
                cyc += 2;
                cur_pc = 0x80103BC0;
            }
            0x80103B24 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103BAC } else { 0x80103B2C };
            }
            0x80103B2C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80103B64 } else { 0x80103B3C };
            }
            0x80103B3C => {
                cyc += 2;
                p.r[31] = 0x80103B44;
                p.cycles = cyc; p.pc = 0x800D389C; return;
            }
            0x80103B44 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103B64 } else { 0x80103B50 };
            }
            0x80103B50 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000009;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103B64;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x80103B64 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80103BC0 } else { 0x80103B7C };
            }
            0x80103B7C => {
                cyc += 2;
                p.r[31] = 0x80103B84;
                p.cycles = cyc; p.pc = 0x800D38A8; return;
            }
            0x80103B84 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103BC0 } else { 0x80103B90 };
            }
            0x80103B90 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000009;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103BA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x80103BA4 => {
                cyc += 2;
                cur_pc = 0x80103BC0;
            }
            0x80103BAC => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = 0x00000009;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103BC0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D3304; return;
            }
            0x80103BC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103BE0 } else { 0x80103BD0 };
            }
            0x80103BD0 => {
                cyc += 4;
                p.w8(p.r[21].wrapping_add(0x0000001B), 0u32 as u8);
                p.r[4] = p.r[17];
                p.r[31] = 0x80103BE0;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x80104F70; return;
            }
            0x80103BE0 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80103C08 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80103C68; return; }
                cur_pc = 0x80103C28;
            }
            0x80103C28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000007C8);
                cur_pc = if b_taken { 0x80103C40 } else { 0x80103C38 };
            }
            0x80103C38 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                cur_pc = 0x80103C54;
            }
            0x80103C40 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000007C8);
                if b_taken { p.cycles = cyc; p.pc = 0x80103C8C; return; }
                cur_pc = 0x80103C50;
            }
            0x80103C50 => {
                cyc += 1;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = 0x80103C54;
            }
            0x80103C54 => {
                cyc += 2;
                p.r[31] = 0x80103C5C;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x801073B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103c5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103C5C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x000000E9), 0u32 as u8);
                cur_pc = 0x80103C8C;
            }
            0x80103C68 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E7)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80103C8C } else { 0x80103C78 };
            }
            0x80103C78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80103C8C } else { 0x80103C88 };
            }
            0x80103C88 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x000000E9), p.r[2] as u8);
                cur_pc = 0x80103C8C;
            }
            0x80103C8C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80103CA0 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x80103F6C; return; }
                cur_pc = 0x80103CC8;
            }
            0x80103CC8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000037)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103CE0 } else { 0x80103CDC };
            }
            0x80103CDC => {
                cyc += 1;
                p.r[18] = 0x00000003;
                cur_pc = 0x80103CE0;
            }
            0x80103CE0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103CF4 } else { 0x80103CF0 };
            }
            0x80103CF0 => {
                cyc += 1;
                p.r[18] = 0x00000002;
                cur_pc = 0x80103CF4;
            }
            0x80103CF4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103D08 } else { 0x80103D04 };
            }
            0x80103D04 => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x80103D08;
            }
            0x80103D08 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80103D24 } else { 0x80103D20 };
            }
            0x80103D20 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80103D24;
            }
            0x80103D24 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103D58 } else { 0x80103D30 };
            }
            0x80103D30 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103D58 } else { 0x80103D44 };
            }
            0x80103D44 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000075)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80103D58 } else { 0x80103D54 };
            }
            0x80103D54 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000005F), p.r[2] as u8);
                cur_pc = 0x80103D58;
            }
            0x80103D58 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[18] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80103D80 } else { 0x80103D7C };
            }
            0x80103D7C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80103D80;
            }
            0x80103D80 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80103E64; return; }
                cur_pc = 0x80103D8C;
            }
            0x80103D8C => {
                cyc += 3;
                p.r[16] = p.r8(p.r[17].wrapping_add(0x00000812)) as u32;
                p.r[31] = 0x80103D98;
                p.r[16] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80103D98 => {
                cyc += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80103E40; return; }
                cur_pc = 0x80103DC0;
            }
            0x80103DC0 => {
                cyc += 8;
                p.w8(p.r[17].wrapping_add(0x0000080D), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x80103DF0 } else { 0x80103DE0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103de0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103DE0 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                cur_pc = 0x80103DF8;
            }
            0x80103DF0 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), p.r[2] as u8);
                cur_pc = 0x80103DF8;
            }
            0x80103DF8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x00000030;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80103E64 } else { 0x80103E08 };
            }
            0x80103E08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103E24 } else { 0x80103E18 };
            }
            0x80103E18 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), 0u32 as u8);
                cur_pc = 0x80103E64;
            }
            0x80103E24 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80103E64 } else { 0x80103E34 };
            }
            0x80103E34 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                cur_pc = 0x80103E64;
            }
            0x80103E40 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x80103E64 } else { 0x80103E58 };
            }
            0x80103E58 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000570));
                                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                cur_pc = 0x80103E64;
            }
            0x80103E64 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000D4));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0xB60B0000;
                cur_pc = if b_taken { 0x80103F6C } else { 0x80103E74 };
            }
            0x80103E74 => {
                cyc += 14;
                p.r[3] = p.r[3] | 0x60B7;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 1;
                p.r[4] = 0x000000B4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80103EB0 } else { 0x80103EAC };
            }
            0x80103EAC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80103EB0;
            }
            0x80103EB0 => {
                cyc += 8;
                p.r[5] = p.hi;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103F6C } else { 0x80103ED0 };
            }
            0x80103ED0 => {
                cyc += 3;
                p.r[16] = p.r8(p.r[17].wrapping_add(0x00000812)) as u32;
                p.r[31] = 0x80103EDC;
                p.r[16] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80103EDC => {
                cyc += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x80103F44 } else { 0x80103F04 };
            }
            0x80103F04 => {
                cyc += 8;
                p.w8(p.r[17].wrapping_add(0x0000080D), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80103F34 } else { 0x80103F24 };
            }
            0x80103F24 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                cur_pc = 0x80103F6C;
            }
            0x80103F34 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), p.r[3] as u8);
                cur_pc = 0x80103F6C;
            }
            0x80103F44 => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x80103F6C } else { 0x80103F60 };
            }
            0x80103F60 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000570));
                                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                cur_pc = 0x80103F6C;
            }
            0x80103F6C => {
                cyc += 2;
                p.r[31] = 0x80103F74;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80103F74 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80103F9C; return; }
                cur_pc = 0x80103F80;
            }
            0x80103F80 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80103F9C; return; }
                cur_pc = 0x80103F90;
            }
            0x80103F90 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000005F), 0u32 as u8);
                p.r[31] = 0x80103F9C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8010FD44; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103f9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80103F9C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80103FB8 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010402C; return; }
                cur_pc = 0x80103FF4;
            }
            0x80103FF4 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104008;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

