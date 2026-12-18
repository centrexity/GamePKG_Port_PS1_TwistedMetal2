// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DA280 {
        if v_pc >= 0x800D8E18 && v_pc <= 0x800D90C0 { f_800d8e18(p); return; }
        if v_pc >= 0x800D90DC && v_pc <= 0x800D935C { f_800d90dc(p); return; }
        if v_pc >= 0x800D9360 && v_pc <= 0x800D9574 { f_800d9360(p); return; }
        if v_pc >= 0x800D95F4 && v_pc <= 0x800D9870 { f_800d95f4(p); return; }
        if v_pc >= 0x800D98AC && v_pc <= 0x800D9B18 { f_800d98ac(p); return; }
        if v_pc >= 0x800D9B20 && v_pc <= 0x800D9D6C { f_800d9b20(p); return; }
        if v_pc >= 0x800D9D78 && v_pc <= 0x800DA018 { f_800d9d78(p); return; }
        if v_pc >= 0x800DA01C && v_pc <= 0x800DA278 { f_800da01c(p); return; }
    } else {
        if v_pc >= 0x800DA280 && v_pc <= 0x800DA418 { f_800da280(p); return; }
        if v_pc >= 0x800DA448 && v_pc <= 0x800DA648 { f_800da448(p); return; }
        if v_pc >= 0x800DA654 && v_pc <= 0x800DA730 { f_800da654(p); return; }
        if v_pc >= 0x800DA734 && v_pc <= 0x800DA874 { f_800da734(p); return; }
        if v_pc >= 0x800DA880 && v_pc <= 0x800DA960 { f_800da880(p); return; }
        if v_pc >= 0x800DA964 && v_pc <= 0x800DAA94 { f_800da964(p); return; }
        if v_pc >= 0x800DAAB4 && v_pc <= 0x800DABEC { f_800daab4(p); return; }
        if v_pc >= 0x800DAC08 && v_pc <= 0x800DAD30 { f_800dac08(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d8e18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D8E18 => {
                p.cycles += 155;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[4] = p.r[6] << 3;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[4] = p.r[6] << 3;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000168), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000169), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000162), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[4].wrapping_add(0x00000166), p.r[2] as u16);
                let b_taken = (p.r[8] as i32) >= 0;
                p.pc = if b_taken { 0x800D9098 } else { 0x800D9084 };
            }
            0x800D9084 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[8] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D9098;
            }
            0x800D9098 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D8D10 } else { 0x800D90B4 };
                if b_taken { return; }
            }
            0x800D90B4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D90C0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801A0000;
                p.r[16] = p.r[16].wrapping_add(0x00005B08);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = 0x800D90DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d90dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D90DC => {
                p.cycles += 2;
                p.r[31] = 0x800D90E4;
                p.pc = 0x8014952C;
                return;
            }
            0x800D90E4 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x800D90F4;
                p.pc = 0x80149444;
                return;
            }
            0x800D90F4 => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF1);
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[17] as u8);
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D90DC } else { 0x800D9134 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D9134 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D914C => {
                p.cycles += 19;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[3] as u16);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9198 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r[16] << 16;
                p.pc = 0x800D91AC;
            }
            0x800D91AC => {
                p.cycles += 3;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800D91B8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D914C;
                return;
            }
            0x800D91B8 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                p.pc = if b_taken { 0x800D91AC } else { 0x800D91C8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D91C8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D91DC => {
                p.cycles += 4;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 4;
                p.pc = if b_taken { 0x800D922C } else { 0x800D91EC };
            }
            0x800D91EC => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r[2] << 2;
                p.pc = 0x800D9204;
            }
            0x800D9204 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D9230 } else { 0x800D921C };
            }
            0x800D921C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000003D4);
                p.pc = if b_taken { 0x800D9204 } else { 0x800D922C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D922C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D9230;
            }
            0x800D9230 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9238 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000045)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[19].wrapping_add(0x00000045), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000045)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800D953C } else { 0x800D9278 };
                if b_taken { return; }
            }
            0x800D9278 => {
                p.cycles += 17;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.w8(p.r[19].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[4] << 1;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000044)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[5].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x800D92C0 } else { 0x800D92BC };
            }
            0x800D92BC => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x00000040), 0u32 as u8);
                p.pc = 0x800D92C0;
            }
            0x800D92C0 => {
                p.cycles += 39;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[20].wrapping_add(0x00000001);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[8] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[7] = p.r[19].wrapping_add(p.r[2]);
                p.r[4] = p.r[20].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.w16(p.r[8].wrapping_add(0x00000156), p.r[5] as u16);
                p.w16(p.r[8].wrapping_add(0x00000152), p.r[6] as u16);
                p.w16(p.r[7].wrapping_add(0x00000156), p.r[4] as u16);
                p.w16(p.r[7].wrapping_add(0x00000152), p.r[5] as u16);
                p.r[5] = p.r[19].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000156), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000152), p.r[4] as u16);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[19].wrapping_add(0x00000041), p.r[2] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D9360 } else { 0x800D935C };
                if b_taken { return; }
            }
            0x800D935C => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x00000041), 0u32 as u8);
                p.pc = 0x800D9360;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d9360(p: &mut Psx) {
    match p.pc {
            0x800D9360 => {
                p.cycles += 24;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[20] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.r[2] = p.r[20].wrapping_add(0x00000002);
                p.w16(p.r[8].wrapping_add(0x00000154), p.r[17] as u16);
                p.w16(p.r[8].wrapping_add(0x00000150), p.r[3] as u16);
                p.w16(p.r[7].wrapping_add(0x00000154), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x00000150), p.r[17] as u16);
                p.w16(p.r[5].wrapping_add(0x00000154), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000150), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D93C0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D93C0 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D9440;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D9440 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[17].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D94C0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D94C0 => {
                p.cycles += 29;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[6] = p.r[20] << 3;
                p.r[6] = p.r[6].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[6].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[6].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000045), p.r[2] as u8);
                p.r[31] = 0x800D9534;
                p.pc = 0x800D8CEC;
                return;
            }
            0x800D9534 => {
                p.cycles += 2;
                p.pc = 0x800D96D4;
                return;
            }
            0x800D953C => {
                p.cycles += 14;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000041)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[20] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D9574;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D9574 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D95F4;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d95f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D95F4 => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800D9674;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D9674 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000004C), p.r[2] as u16);
                p.pc = 0x800D96D4;
            }
            0x800D96D4 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D96F8 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000045), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000041), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000044), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D9750 } else { 0x800D9744 };
            }
            0x800D9744 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                p.pc = 0x800D9778;
            }
            0x800D9750 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D9774 } else { 0x800D9768 };
            }
            0x800D9768 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                p.pc = 0x800D9778;
            }
            0x800D9774 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.pc = 0x800D9778;
            }
            0x800D9778 => {
                p.cycles += 30;
                                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w16(p.r[5].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D97FC } else { 0x800D97F0 };
            }
            0x800D97F0 => {
                p.cycles += 3;
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x800D9804;
            }
            0x800D97FC => {
                p.cycles += 2;
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x800D9804;
            }
            0x800D9804 => {
                p.cycles += 2;
                p.r[31] = 0x800D980C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x800D980C => {
                p.cycles += 7;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0u32 | 0x80;
                p.r[7] = 0u32 | 0x80;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800D9828;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D9828 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000046), 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9840 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9860;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800DA044;
                return;
            }
            0x800D9860 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[18] as i32) < 0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D98C0 } else { 0x800D9870 };
                if b_taken { return; }
            }
            0x800D9870 => {
                p.cycles += 15;
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0u32 | 0x80;
                p.r[16] = p.r[18] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0u32 | 0xA;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[17] as u16);
                p.r[31] = 0x800D98AC;
                p.r[7] = 0u32 | 0x80;
                p.pc = 0x800D8A7C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d98ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D98AC => {
                p.cycles += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[17] as u16);
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D98C4;
            }
            0x800D98C0 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D98C4;
            }
            0x800D98C4 => {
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
            0x800D98E0 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9904;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800DA044;
                return;
            }
            0x800D9904 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D99EC } else { 0x800D9914 };
            }
            0x800D9914 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000080));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[17] << 4;
                p.pc = if b_taken { 0x800D9950 } else { 0x800D9924 };
            }
            0x800D9924 => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.pc = 0x800D9950;
            }
            0x800D9950 => {
                p.cycles += 24;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xFF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00005B4C), p.r[2] as u8);
                p.r[31] = 0x800D99B0;
                p.r[7] = 0u32 | 0xFF;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D99B0 => {
                p.cycles += 15;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x33;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00005B44), p.r[18]);
                p.r[4] = p.r[4] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[4] as u16);
                p.pc = 0x800D99EC;
            }
            0x800D99EC => {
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
            0x800D9A08 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D9A24;
                p.pc = 0x800D9F40;
                return;
            }
            0x800D9A24 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D9AD0 } else { 0x800D9A34 };
            }
            0x800D9A34 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000084));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] << 4;
                p.pc = if b_taken { 0x800D9A70 } else { 0x800D9A44 };
            }
            0x800D9A44 => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.pc = 0x800D9A70;
            }
            0x800D9A70 => {
                p.cycles += 24;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005BF8));
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32 | 0x96;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[4] as u16);
                p.r[4] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00005B4C), p.r[4] as u8);
                p.r[4] = 0u32 | 0x2B;
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[4] as u16);
                p.pc = 0x800D9AD0;
            }
            0x800D9AD0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9AE0 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800D9B00;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800DA044;
                return;
            }
            0x800D9B00 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = if (p.r[16] as i32) < 50 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D9B18 } else { 0x800D9B10 };
            }
            0x800D9B10 => {
                p.cycles += 2;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9BD0;
                return;
            }
            0x800D9B18 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 4;
                p.pc = if b_taken { 0x800D9B40 } else { 0x800D9B20 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d9b20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D9B20 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0xF;
                p.pc = 0x800D9B5C;
            }
            0x800D9B40 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x4;
                p.pc = 0x800D9B5C;
            }
            0x800D9B5C => {
                p.cycles += 24;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[3] as u16);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x20;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000006C));
                p.r[6] = 0u32 | 0x20;
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.w32(p.r[8].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800D9BBC;
                p.r[7] = 0u32 | 0x9F;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D9BBC => {
                p.cycles += 5;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[3] = 0u32 | 0xE;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.pc = 0x800D9BD0;
            }
            0x800D9BD0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9BE8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800D9BF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D9F40;
                return;
            }
            0x800D9BF8 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) < 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D9C44 } else { 0x800D9C08 };
            }
            0x800D9C08 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xFA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800D9C18;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D9C18 => {
                p.cycles += 11;
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0xC;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.pc = 0x800D9C44;
            }
            0x800D9C44 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9C5C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9C78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800DA044;
                return;
            }
            0x800D9C78 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D9D1C } else { 0x800D9C88 };
            }
            0x800D9C88 => {
                p.cycles += 26;
                p.r[5] = 0u32 | 0xFF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0u32 | 0x25;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[3] as u16);
                p.r[31] = 0x800D9CF0;
                p.r[7] = 0u32 | 0x96;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D9CF0 => {
                p.cycles += 11;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000088));
                p.r[3] = 0u32 | 0x3D;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.w32(p.r[5].wrapping_add(0x0000011C), p.r[4]);
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9D20;
            }
            0x800D9D1C => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9D20;
            }
            0x800D9D20 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9D38 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[31] = 0x800D9D54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800DA044;
                return;
            }
            0x800D9D54 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D9E48 } else { 0x800D9D64 };
                if b_taken { return; }
            }
            0x800D9D64 => {
                p.cycles += 2;
                p.r[31] = 0x800D9D6C;
                p.pc = 0x80138888;
                return;
            }
            0x800D9D6C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 4;
                p.pc = if b_taken { 0x800D9D98 } else { 0x800D9D78 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d9d78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D9D78 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x63;
                p.pc = 0x800D9DB4;
            }
            0x800D9D98 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x14;
                p.pc = 0x800D9DB4;
            }
            0x800D9DB4 => {
                p.cycles += 27;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[3] as u16);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xFF;
                p.r[16] = p.r[17] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x25;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[2] as u16);
                p.r[31] = 0x800D9E20;
                p.r[7] = 0u32 | 0x96;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800D9E20 => {
                p.cycles += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000088));
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x3D;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[3] as u16);
                p.w32(p.r[5].wrapping_add(0x0000011C), p.r[4]);
                p.pc = 0x800D9E48;
            }
            0x800D9E48 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D9E60 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[10] = 0x80180000;
                p.r[10] = p.r[10].wrapping_add(0x00000A64);
                p.r[2] = p.op_lwl(p.r[10].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[10].wrapping_add(0x00000000), p.r[2]);
                p.r[8] = p.op_lwl(p.r[10].wrapping_add(0x00000007), p.r[8]);
                p.r[8] = p.op_lwr(p.r[10].wrapping_add(0x00000004), p.r[8]);
                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.op_swl(p.r[29].wrapping_add(0x0000001F), p.r[8]);
                p.op_swr(p.r[29].wrapping_add(0x0000001C), p.r[8]);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800D9EA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x800DA448;
                return;
            }
            0x800D9EA4 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.pc = if b_taken { 0x800D9F30 } else { 0x800D9EB4 };
            }
            0x800D9EB4 => {
                p.cycles += 26;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000007C));
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x64;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B10), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0A), p.r[2] as u16);
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x800D9F30 } else { 0x800D9F1C };
            }
            0x800D9F1C => {
                p.cycles += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[5]);
                p.pc = 0x800D9F30;
            }
            0x800D9F30 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[4].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x800D9F40 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D9F78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D91DC;
                return;
            }
            0x800D9F78 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) < 0;
                p.r[16] = p.r[17] << 4;
                p.pc = if b_taken { 0x800DA018 } else { 0x800D9F84 };
            }
            0x800D9F84 => {
                p.cycles += 19;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005B08);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000068));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800D9FD0;
                p.pc = 0x800D96F8;
                return;
            }
            0x800D9FD0 => {
                p.cycles += 10;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[20] as u16);
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[21] as u16);
                p.r[31] = 0x800D9FF8;
                p.pc = 0x800D8AD4;
                return;
            }
            0x800D9FF8 => {
                p.cycles += 2;
                p.r[31] = 0x800DA000;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D8CEC;
                return;
            }
            0x800DA000 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DA00C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DA00C => {
                p.cycles += 3;
                p.r[2] = p.r[17] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DA01C;
                return;
            }
            0x800DA018 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DA01C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da01c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA01C => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DA044 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA088;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D91DC;
                return;
            }
            0x800DA088 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                p.pc = if b_taken { 0x800DA09C } else { 0x800DA094 };
            }
            0x800DA094 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DA160;
            }
            0x800DA09C => {
                p.cycles += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005B08);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xB;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA0E0;
                p.pc = 0x800D96F8;
                return;
            }
            0x800DA0E0 => {
                p.cycles += 15;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000068));
                p.r[5] = 0u32 | 0x40;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x32;
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[7]);
                p.r[31] = 0x800DA11C;
                p.r[7] = 0u32 | 0x40;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DA11C => {
                p.cycles += 2;
                p.r[31] = 0x800DA124;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D8AD4;
                return;
            }
            0x800DA124 => {
                p.cycles += 2;
                p.r[31] = 0x800DA12C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D8CEC;
                return;
            }
            0x800DA12C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DA138;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DA138 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DA154 } else { 0x800DA148 };
            }
            0x800DA148 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA15C;
            }
            0x800DA154 => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA15C;
            }
            0x800DA15C => {
                p.cycles += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DA160;
            }
            0x800DA160 => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x800DA190 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA1D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D91DC;
                return;
            }
            0x800DA1D4 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                p.pc = if b_taken { 0x800DA1E8 } else { 0x800DA1E0 };
            }
            0x800DA1E0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DA2BC;
                return;
            }
            0x800DA1E8 => {
                p.cycles += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005B08);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA22C;
                p.pc = 0x800D96F8;
                return;
            }
            0x800DA22C => {
                p.cycles += 19;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0x80;
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.r[7] = 0u32 | 0x20;
                p.w16(p.r[16].wrapping_add(0x00000046), p.r[2] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800DA278;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DA278 => {
                p.cycles += 2;
                p.r[31] = 0x800DA280;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D8AD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da280(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA280 => {
                p.cycles += 2;
                p.r[31] = 0x800DA288;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D8CEC;
                return;
            }
            0x800DA288 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DA294;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DA294 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DA2B0 } else { 0x800DA2A4 };
            }
            0x800DA2A4 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA2B8;
            }
            0x800DA2B0 => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA2B8;
            }
            0x800DA2B8 => {
                p.cycles += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DA2BC;
            }
            0x800DA2BC => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x800DA2EC => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA330;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D91DC;
                return;
            }
            0x800DA330 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                p.pc = if b_taken { 0x800DA344 } else { 0x800DA33C };
            }
            0x800DA33C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DA418;
            }
            0x800DA344 => {
                p.cycles += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005B08);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA388;
                p.pc = 0x800D96F8;
                return;
            }
            0x800DA388 => {
                p.cycles += 19;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0x80;
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.r[7] = 0u32 | 0x20;
                p.w16(p.r[16].wrapping_add(0x00000046), p.r[2] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800DA3D4;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DA3D4 => {
                p.cycles += 2;
                p.r[31] = 0x800DA3DC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D8AD4;
                return;
            }
            0x800DA3DC => {
                p.cycles += 2;
                p.r[31] = 0x800DA3E4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D8CEC;
                return;
            }
            0x800DA3E4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DA3F0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DA3F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DA40C } else { 0x800DA400 };
            }
            0x800DA400 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA414;
            }
            0x800DA40C => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA414;
            }
            0x800DA414 => {
                p.cycles += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DA418;
            }
            0x800DA418 => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA448 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA494;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D91DC;
                return;
            }
            0x800DA494 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                p.pc = if b_taken { 0x800DA4A8 } else { 0x800DA4A0 };
            }
            0x800DA4A0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DA580;
            }
            0x800DA4A8 => {
                p.cycles += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005B08);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x29;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA4EC;
                p.pc = 0x800D96F8;
                return;
            }
            0x800DA4EC => {
                p.cycles += 22;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000078));
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[22]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[23] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[5] = p.r16(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r16(p.r[20].wrapping_add(0x00000002)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DA544;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DA544 => {
                p.cycles += 2;
                p.r[31] = 0x800DA54C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D8AD4;
                return;
            }
            0x800DA54C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DA558;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DA558 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DA574 } else { 0x800DA568 };
            }
            0x800DA568 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA57C;
            }
            0x800DA574 => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                p.pc = 0x800DA57C;
            }
            0x800DA57C => {
                p.cycles += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DA580;
            }
            0x800DA580 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800DA5B4 => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[17] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[18] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800DA610;
                p.r[20] = p.r[6].wrapping_sub(p.r[3]);
                p.pc = 0x80140E04;
                return;
            }
            0x800DA610 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[4].wrapping_add(0x00001000);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA624 } else { 0x800DA620 };
            }
            0x800DA620 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x00001FFF);
                p.pc = 0x800DA624;
            }
            0x800DA624 => {
                p.cycles += 5;
                p.r[19] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[19] << 12;
                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[3] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA63C } else { 0x800DA638 };
            }
            0x800DA638 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DA63C;
            }
            0x800DA63C => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA648 } else { 0x800DA644 };
            }
            0x800DA644 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800DA648;
            }
            0x800DA648 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA658 } else { 0x800DA654 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da654(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA654 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800DA658;
            }
            0x800DA658 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA664 } else { 0x800DA660 };
            }
            0x800DA660 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.pc = 0x800DA664;
            }
            0x800DA664 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = if b_taken { 0x800DA678 } else { 0x800DA670 };
            }
            0x800DA670 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.pc = 0x800DA67C;
            }
            0x800DA678 => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x800DA67C;
            }
            0x800DA67C => {
                p.cycles += 2;
                p.r[31] = 0x800DA684;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800DA684 => {
                p.cycles += 4;
                p.r[3] = 0u32 | 0x1000;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA698 } else { 0x800DA694 };
            }
            0x800DA694 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800DA698;
            }
            0x800DA698 => {
                p.cycles += 7;
                p.r[17] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[17] << 12;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFBFF);
                p.r[2] = if p.r[2] < 0x000007FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1400;
                p.pc = if b_taken { 0x800DA6D0 } else { 0x800DA6B4 };
            }
            0x800DA6B4 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_sub(p.r[17]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DA6C4 } else { 0x800DA6C0 };
            }
            0x800DA6C0 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800DA6C4;
            }
            0x800DA6C4 => {
                p.cycles += 3;
                p.r[17] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[17] << 12;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800DA6D0;
            }
            0x800DA6D0 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[19]);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800DA700 } else { 0x800DA6F8 };
            }
            0x800DA6F8 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00001000);
                p.r[2] = p.r[19].wrapping_sub(p.r[4]);
                p.pc = 0x800DA700;
            }
            0x800DA700 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DA710 } else { 0x800DA70C };
            }
            0x800DA70C => {
                p.cycles += 1;
                p.r[19] = p.r[19].wrapping_add(0xFFFFF000);
                p.pc = 0x800DA710;
            }
            0x800DA710 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x29;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[4].wrapping_sub(p.r[19]);
                p.pc = if b_taken { 0x800DA744 } else { 0x800DA728 };
                if b_taken { return; }
            }
            0x800DA728 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA734 } else { 0x800DA730 };
                if b_taken { return; }
            }
            0x800DA730 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA734;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da734(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA734 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 342 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DA744 } else { 0x800DA740 };
            }
            0x800DA740 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.pc = 0x800DA744;
            }
            0x800DA744 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[19]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DA758 } else { 0x800DA754 };
            }
            0x800DA754 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DA758;
            }
            0x800DA758 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800DA784 } else { 0x800DA76C };
            }
            0x800DA76C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x000000A4), p.r[19] as u16);
                p.pc = 0x800DA7CC;
            }
            0x800DA784 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA7AC } else { 0x800DA78C };
            }
            0x800DA78C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32 | 0x1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.pc = 0x800DA7C8;
            }
            0x800DA7AC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.pc = 0x800DA7C8;
            }
            0x800DA7C8 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000000A4), p.r[3] as u16);
                p.pc = 0x800DA7CC;
            }
            0x800DA7CC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x29;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DAA3C } else { 0x800DA7E4 };
                if b_taken { return; }
            }
            0x800DA7E4 => {
                p.cycles += 2;
                p.r[31] = 0x800DA7EC;
                p.pc = 0x80138888;
                return;
            }
            0x800DA7EC => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DA80C } else { 0x800DA808 };
            }
            0x800DA808 => {
                p.cycles += 1;
                p.on_break(0x800DA808);
                return;
            }
            0x800DA80C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DA824 } else { 0x800DA818 };
            }
            0x800DA818 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DA824 } else { 0x800DA820 };
            }
            0x800DA820 => {
                p.cycles += 1;
                p.on_break(0x800DA820);
                return;
            }
            0x800DA824 => {
                p.cycles += 19;
                p.r[4] = p.hi;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[3] as u16);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800DA874 } else { 0x800DA870 };
            }
            0x800DA870 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800DA874;
            }
            0x800DA874 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA884 } else { 0x800DA880 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da880(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA880 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA884;
            }
            0x800DA884 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DA894 } else { 0x800DA890 };
            }
            0x800DA890 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DA894;
            }
            0x800DA894 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA8D0 } else { 0x800DA8A0 };
            }
            0x800DA8A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA8BC } else { 0x800DA8B8 };
            }
            0x800DA8B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA8BC;
            }
            0x800DA8BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA97C } else { 0x800DA8C8 };
                if b_taken { return; }
            }
            0x800DA8C8 => {
                p.cycles += 2;
                p.pc = 0x800DA8F8;
            }
            0x800DA8D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA8EC } else { 0x800DA8E8 };
            }
            0x800DA8E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA8EC;
            }
            0x800DA8EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA97C } else { 0x800DA8F8 };
                if b_taken { return; }
            }
            0x800DA8F8 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA91C } else { 0x800DA918 };
            }
            0x800DA918 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA91C;
            }
            0x800DA91C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DA92C } else { 0x800DA928 };
            }
            0x800DA928 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DA92C;
            }
            0x800DA92C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA948 } else { 0x800DA938 };
            }
            0x800DA938 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DA958;
            }
            0x800DA948 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DA958;
            }
            0x800DA958 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DA964 } else { 0x800DA960 };
                if b_taken { return; }
            }
            0x800DA960 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DA964;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da964(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DA964 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DA9AC } else { 0x800DA974 };
            }
            0x800DA974 => {
                p.cycles += 2;
                p.pc = 0x800DAA3C;
            }
            0x800DA97C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DA99C } else { 0x800DA998 };
            }
            0x800DA998 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DA99C;
            }
            0x800DA99C => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DAA3C } else { 0x800DA9AC };
            }
            0x800DA9AC => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800DA9DC } else { 0x800DA9D8 };
            }
            0x800DA9D8 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800DA9DC;
            }
            0x800DA9DC => {
                p.cycles += 2;
                p.r[31] = 0x800DA9E4;
                p.pc = 0x80138888;
                return;
            }
            0x800DA9E4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAA10 } else { 0x800DA9F0 };
            }
            0x800DA9F0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xFF;
                p.pc = 0x800DAA2C;
            }
            0x800DAA10 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000006C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DAA2C;
            }
            0x800DAA2C => {
                p.cycles += 4;
                p.r[7] = 0u32 | 0xFF;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DAA3C;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DAA3C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x31;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DAAB4 } else { 0x800DAA54 };
                if b_taken { return; }
            }
            0x800DAA54 => {
                p.cycles += 2;
                p.r[31] = 0x800DAA5C;
                p.pc = 0x80138888;
                return;
            }
            0x800DAA5C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DAA7C } else { 0x800DAA78 };
            }
            0x800DAA78 => {
                p.cycles += 1;
                p.on_break(0x800DAA78);
                return;
            }
            0x800DAA7C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DAA94 } else { 0x800DAA88 };
            }
            0x800DAA88 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DAA94 } else { 0x800DAA90 };
            }
            0x800DAA90 => {
                p.cycles += 1;
                p.on_break(0x800DAA90);
                return;
            }
            0x800DAA94 => {
                p.cycles += 8;
                p.r[4] = p.hi;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[3] as u16);
                p.pc = 0x800DAAB4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800daab4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DAAB4 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DAAEC } else { 0x800DAAD8 };
            }
            0x800DAAD8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x800DAAEC;
            }
            0x800DAAEC => {
                p.cycles += 6;
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAB14 } else { 0x800DAB04 };
            }
            0x800DAB04 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.pc = 0x800DAB14;
            }
            0x800DAB14 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[17]);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800DAB44 } else { 0x800DAB3C };
            }
            0x800DAB3C => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00001000);
                p.r[2] = p.r[17].wrapping_sub(p.r[4]);
                p.pc = 0x800DAB44;
            }
            0x800DAB44 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DAB54 } else { 0x800DAB50 };
            }
            0x800DAB50 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF000);
                p.pc = 0x800DAB54;
            }
            0x800DAB54 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[17]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DAB68 } else { 0x800DAB64 };
            }
            0x800DAB64 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DAB68;
            }
            0x800DAB68 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800DAB88 } else { 0x800DAB7C };
            }
            0x800DAB7C => {
                p.cycles += 3;
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[17] as u16);
                p.pc = 0x800DABB4;
            }
            0x800DAB88 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DABA0 } else { 0x800DAB90 };
            }
            0x800DAB90 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800DABB0;
            }
            0x800DABA0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DABB0;
            }
            0x800DABB0 => {
                p.cycles += 1;
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x800DABB4;
            }
            0x800DABB4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x29;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DABE4 } else { 0x800DABCC };
            }
            0x800DABCC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x31;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DAC40 } else { 0x800DABE4 };
                if b_taken { return; }
            }
            0x800DABE4 => {
                p.cycles += 2;
                p.r[31] = 0x800DABEC;
                p.pc = 0x80138888;
                return;
            }
            0x800DABEC => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 15) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DAC0C } else { 0x800DAC08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dac08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DAC08 => {
                p.cycles += 1;
                p.on_break(0x800DAC08);
                return;
            }
            0x800DAC0C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DAC24 } else { 0x800DAC18 };
            }
            0x800DAC18 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DAC24 } else { 0x800DAC20 };
            }
            0x800DAC20 => {
                p.cycles += 1;
                p.on_break(0x800DAC20);
                return;
            }
            0x800DAC24 => {
                p.cycles += 7;
                p.r[3] = p.hi;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x800DAC40;
            }
            0x800DAC40 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DAC78 } else { 0x800DAC64 };
            }
            0x800DAC64 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x800DAC78;
            }
            0x800DAC78 => {
                p.cycles += 6;
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DACA0 } else { 0x800DAC90 };
            }
            0x800DAC90 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x800DACA0;
            }
            0x800DACA0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x33;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB0D8 } else { 0x800DACB8 };
                if b_taken { return; }
            }
            0x800DACB8 => {
                p.cycles += 11;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800DACE8 } else { 0x800DACE4 };
            }
            0x800DACE4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800DACE8;
            }
            0x800DACE8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DACF8 } else { 0x800DACF4 };
            }
            0x800DACF4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DACF8;
            }
            0x800DACF8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DAD08 } else { 0x800DAD04 };
            }
            0x800DAD04 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DAD08;
            }
            0x800DAD08 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAD44 } else { 0x800DAD14 };
                if b_taken { return; }
            }
            0x800DAD14 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAD30 } else { 0x800DAD2C };
            }
            0x800DAD2C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAD30;
            }
            0x800DAD30 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DADF0 } else { 0x800DAD3C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

