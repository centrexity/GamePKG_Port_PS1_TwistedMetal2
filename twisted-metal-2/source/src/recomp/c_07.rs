// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DAF3C {
        if v_pc < 0x800DA808 {
            if v_pc >= 0x800DA000 && v_pc <= 0x800DA280 { f_800da000(p); return; }
            if v_pc >= 0x800DA288 && v_pc <= 0x800DA4EC { f_800da288(p); return; }
            if v_pc >= 0x800DA544 && v_pc <= 0x800DA694 { f_800da544(p); return; }
            if v_pc >= 0x800DA698 && v_pc <= 0x800DA7EC { f_800da698(p); return; }
        } else {
            if v_pc >= 0x800DA808 && v_pc <= 0x800DA938 { f_800da808(p); return; }
            if v_pc >= 0x800DA948 && v_pc <= 0x800DAAB4 { f_800da948(p); return; }
            if v_pc >= 0x800DAAD8 && v_pc <= 0x800DAC24 { f_800daad8(p); return; }
            if v_pc >= 0x800DAC40 && v_pc <= 0x800DADA0 { f_800dac40(p); return; }
            if v_pc >= 0x800DADAC && v_pc <= 0x800DAF30 { f_800dadac(p); return; }
        }
    } else {
        if v_pc < 0x800DB99C {
            if v_pc >= 0x800DAF3C && v_pc <= 0x800DB08C { f_800daf3c(p); return; }
            if v_pc >= 0x800DB094 && v_pc <= 0x800DB35C { f_800db094(p); return; }
            if v_pc >= 0x800DB364 && v_pc <= 0x800DB500 { f_800db364(p); return; }
            if v_pc >= 0x800DB504 && v_pc <= 0x800DB6A8 { f_800db504(p); return; }
            if v_pc >= 0x800DB6B4 && v_pc <= 0x800DB994 { f_800db6b4(p); return; }
        } else {
            if v_pc >= 0x800DB99C && v_pc <= 0x800DBB54 { f_800db99c(p); return; }
            if v_pc >= 0x800DBB58 && v_pc <= 0x800DBCB8 { f_800dbb58(p); return; }
            if v_pc >= 0x800DBCC4 && v_pc <= 0x800DBE2C { f_800dbcc4(p); return; }
            if v_pc >= 0x800DBE3C && v_pc <= 0x800DBF84 { f_800dbe3c(p); return; }
            if v_pc >= 0x800DBF90 && v_pc <= 0x800DBFD0 { f_800dbf90(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800da000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA000 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DA00C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DA00C => {
                cyc += 3;
                p.r[2] = p.r[17] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DA01C;
            }
            0x800DA018 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800DA01C;
            }
            0x800DA01C => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x800DA044 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA088;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D91DC; return;
            }
            0x800DA088 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800DA09C } else { 0x800DA094 };
            }
            0x800DA094 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800DA160;
            }
            0x800DA09C => {
                cyc += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5B08;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16];
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19];
                p.r[6] = p.r[20];
                p.r[2] = 0x0000000B;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA0E0;
                p.cycles = cyc; p.pc = 0x800D96F8; return;
            }
            0x800DA0E0 => {
                cyc += 15;
                p.r[4] = p.r[17];
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000068));
                p.r[5] = 0x00000040;
                p.r[6] = 0x00000000;
                p.r[3] = 0x00000032;
                p.r[2] = 0x00000096;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[7]);
                p.r[31] = 0x800DA11C;
                p.r[7] = 0x00000040;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DA11C => {
                cyc += 2;
                p.r[31] = 0x800DA124;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D8AD4; return;
            }
            0x800DA124 => {
                cyc += 2;
                p.r[31] = 0x800DA12C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D8CEC; return;
            }
            0x800DA12C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DA138;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DA138 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DA154 } else { 0x800DA148 };
            }
            0x800DA148 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA15C;
            }
            0x800DA154 => {
                cyc += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA15C;
            }
            0x800DA15C => {
                cyc += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DA160;
            }
            0x800DA160 => {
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
            0x800DA190 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA1D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D91DC; return;
            }
            0x800DA1D4 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800DA1E8 } else { 0x800DA1E0 };
            }
            0x800DA1E0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800DA2BC; return;
            }
            0x800DA1E8 => {
                cyc += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5B08;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16];
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19];
                p.r[6] = p.r[20];
                p.r[2] = 0x0000000F;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA22C;
                p.cycles = cyc; p.pc = 0x800D96F8; return;
            }
            0x800DA22C => {
                cyc += 19;
                p.r[4] = p.r[17];
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                p.r[5] = 0x000000FF;
                p.r[6] = 0x00000080;
                p.r[2] = 0x00000096;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.r[7] = 0x00000020;
                p.w16(p.r[16].wrapping_add(0x00000046), p.r[2] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800DA278;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DA278 => {
                cyc += 2;
                p.r[31] = 0x800DA280;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D8AD4; return;
            }
            0x800DA280 => {
                cyc += 2;
                p.r[31] = 0x800DA288;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D8CEC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da288(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA288 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DA294;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DA294 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DA2B0 } else { 0x800DA2A4 };
            }
            0x800DA2A4 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA2B8;
            }
            0x800DA2B0 => {
                cyc += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA2B8;
            }
            0x800DA2B8 => {
                cyc += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DA2BC;
            }
            0x800DA2BC => {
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
            0x800DA2EC => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA330;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D91DC; return;
            }
            0x800DA330 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800DA344 } else { 0x800DA33C };
            }
            0x800DA33C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800DA418;
            }
            0x800DA344 => {
                cyc += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5B08;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16];
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19];
                p.r[6] = p.r[20];
                p.r[2] = 0x0000000F;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA388;
                p.cycles = cyc; p.pc = 0x800D96F8; return;
            }
            0x800DA388 => {
                cyc += 19;
                p.r[4] = p.r[17];
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                p.r[5] = 0x000000FF;
                p.r[6] = 0x00000080;
                p.r[2] = 0x00000096;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.r[7] = 0x00000020;
                p.w16(p.r[16].wrapping_add(0x00000046), p.r[2] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[31] = 0x800DA3D4;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DA3D4 => {
                cyc += 2;
                p.r[31] = 0x800DA3DC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D8AD4; return;
            }
            0x800DA3DC => {
                cyc += 2;
                p.r[31] = 0x800DA3E4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D8CEC; return;
            }
            0x800DA3E4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DA3F0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DA3F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DA40C } else { 0x800DA400 };
            }
            0x800DA400 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA414;
            }
            0x800DA40C => {
                cyc += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA414;
            }
            0x800DA414 => {
                cyc += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DA418;
            }
            0x800DA418 => {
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
            0x800DA448 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[7];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800DA494;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D91DC; return;
            }
            0x800DA494 => {
                cyc += 3;
                p.r[17] = p.r[2];
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[16] = p.r[17] << 4;
                cur_pc = if b_taken { 0x800DA4A8 } else { 0x800DA4A0 };
            }
            0x800DA4A0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800DA580; return;
            }
            0x800DA4A8 => {
                cyc += 17;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5B08;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r[16];
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[19];
                p.r[6] = p.r[21];
                p.r[2] = 0x00000029;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = 0x800DA4EC;
                p.cycles = cyc; p.pc = 0x800D96F8; return;
            }
            0x800DA4EC => {
                cyc += 22;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000078));
                p.r[2] = 0x00000064;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x00000096;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[22]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x00000042), p.r[23] as u16);
                p.w32(p.r[18].wrapping_add(0x0000011C), p.r[3]);
                p.r[5] = p.r16(p.r[20]) as u32;
                p.r[4] = p.r[17];
                p.r[6] = p.r16(p.r[20].wrapping_add(0x00000002)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DA544;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da544(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA544 => {
                cyc += 2;
                p.r[31] = 0x800DA54C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D8AD4; return;
            }
            0x800DA54C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DA558;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DA558 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DA574 } else { 0x800DA568 };
            }
            0x800DA568 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA57C;
            }
            0x800DA574 => {
                cyc += 2;
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[17] << 16;
                cur_pc = 0x800DA57C;
            }
            0x800DA57C => {
                cyc += 1;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DA580;
            }
            0x800DA580 => {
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
            0x800DA5B4 => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[17] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[4] = p.r[17];
                p.r[18] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[18];
                p.r[31] = 0x800DA610;
                p.r[20] = p.r[6].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800DA610 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[3] = p.r[4].wrapping_add(0x00001000);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800DA624 } else { 0x800DA620 };
            }
            0x800DA620 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x00001FFF);
                cur_pc = 0x800DA624;
            }
            0x800DA624 => {
                cyc += 5;
                p.r[19] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[19] << 12;
                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[3] = p.r[17];
                cur_pc = if b_taken { 0x800DA63C } else { 0x800DA638 };
            }
            0x800DA638 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DA63C;
            }
            0x800DA63C => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x800DA648 } else { 0x800DA644 };
            }
            0x800DA644 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800DA648;
            }
            0x800DA648 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DA658 } else { 0x800DA654 };
            }
            0x800DA654 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x800DA658;
            }
            0x800DA658 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[5] = p.r[17];
                cur_pc = if b_taken { 0x800DA664 } else { 0x800DA660 };
            }
            0x800DA660 => {
                cyc += 1;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                cur_pc = 0x800DA664;
            }
            0x800DA664 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                cur_pc = if b_taken { 0x800DA678 } else { 0x800DA670 };
            }
            0x800DA670 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                cur_pc = 0x800DA67C;
            }
            0x800DA678 => {
                cyc += 1;
                p.r[5] = p.r[4].wrapping_add(p.r[3]);
                cur_pc = 0x800DA67C;
            }
            0x800DA67C => {
                cyc += 2;
                p.r[31] = 0x800DA684;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800DA684 => {
                cyc += 4;
                p.r[3] = 0x00001000;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DA698; return; }
                cur_pc = 0x800DA694;
            }
            0x800DA694 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                p.cycles = cyc; p.pc = 0x800DA698; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da698(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA698 => {
                cyc += 7;
                p.r[17] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[17] << 12;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFBFF);
                p.r[2] = if p.r[2] < 0x000007FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00001400;
                cur_pc = if b_taken { 0x800DA6D0 } else { 0x800DA6B4 };
            }
            0x800DA6B4 => {
                cyc += 3;
                p.r[3] = p.r[2].wrapping_sub(p.r[17]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800DA6C4 } else { 0x800DA6C0 };
            }
            0x800DA6C0 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800DA6C4;
            }
            0x800DA6C4 => {
                cyc += 3;
                p.r[17] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[17] << 12;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800DA6D0;
            }
            0x800DA6D0 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[19]);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800DA700 } else { 0x800DA6F8 };
            }
            0x800DA6F8 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00001000);
                p.r[2] = p.r[19].wrapping_sub(p.r[4]);
                cur_pc = 0x800DA700;
            }
            0x800DA700 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DA710 } else { 0x800DA70C };
            }
            0x800DA70C => {
                cyc += 1;
                p.r[19] = p.r[19].wrapping_add(0xFFFFF000);
                cur_pc = 0x800DA710;
            }
            0x800DA710 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000029;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[4].wrapping_sub(p.r[19]);
                cur_pc = if b_taken { 0x800DA744 } else { 0x800DA728 };
            }
            0x800DA728 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA734 } else { 0x800DA730 };
            }
            0x800DA730 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA734;
            }
            0x800DA734 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 342 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DA744 } else { 0x800DA740 };
            }
            0x800DA740 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                cur_pc = 0x800DA744;
            }
            0x800DA744 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[19]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA758 } else { 0x800DA754 };
            }
            0x800DA754 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DA758;
            }
            0x800DA758 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DA784 } else { 0x800DA76C };
            }
            0x800DA76C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[18] = 0x00000000;
                p.r[20] = 0x00000000;
                p.w16(p.r[2].wrapping_add(0x000000A4), p.r[19] as u16);
                cur_pc = 0x800DA7CC;
            }
            0x800DA784 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DA7AC } else { 0x800DA78C };
            }
            0x800DA78C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[18] = 0x00000000;
                p.r[20] = 0x00000001;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                cur_pc = 0x800DA7C8;
            }
            0x800DA7AC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[18] = 0x00000001;
                p.r[20] = 0x00000000;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                cur_pc = 0x800DA7C8;
            }
            0x800DA7C8 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000000A4), p.r[3] as u16);
                cur_pc = 0x800DA7CC;
            }
            0x800DA7CC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000029;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DAA3C; return; }
                cur_pc = 0x800DA7E4;
            }
            0x800DA7E4 => {
                cyc += 2;
                p.r[31] = 0x800DA7EC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800DA7EC => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DA80C } else { 0x800DA808 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da808(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA808 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DA808); return;
            }
            0x800DA80C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DA824 } else { 0x800DA818 };
            }
            0x800DA818 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DA824 } else { 0x800DA820 };
            }
            0x800DA820 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DA820); return;
            }
            0x800DA824 => {
                cyc += 19;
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
                cur_pc = if b_taken { 0x800DA874 } else { 0x800DA870 };
            }
            0x800DA870 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800DA874;
            }
            0x800DA874 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA884 } else { 0x800DA880 };
            }
            0x800DA880 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA884;
            }
            0x800DA884 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA894 } else { 0x800DA890 };
            }
            0x800DA890 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DA894;
            }
            0x800DA894 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DA8D0 } else { 0x800DA8A0 };
            }
            0x800DA8A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA8BC } else { 0x800DA8B8 };
            }
            0x800DA8B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA8BC;
            }
            0x800DA8BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DA97C; return; }
                cur_pc = 0x800DA8C8;
            }
            0x800DA8C8 => {
                cyc += 2;
                cur_pc = 0x800DA8F8;
            }
            0x800DA8D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA8EC } else { 0x800DA8E8 };
            }
            0x800DA8E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA8EC;
            }
            0x800DA8EC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DA97C; return; }
                cur_pc = 0x800DA8F8;
            }
            0x800DA8F8 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA91C } else { 0x800DA918 };
            }
            0x800DA918 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA91C;
            }
            0x800DA91C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA92C } else { 0x800DA928 };
            }
            0x800DA928 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DA92C;
            }
            0x800DA92C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DA948; return; }
                cur_pc = 0x800DA938;
            }
            0x800DA938 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800DA958; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800da948(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DA948 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DA958;
            }
            0x800DA958 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA964 } else { 0x800DA960 };
            }
            0x800DA960 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DA964;
            }
            0x800DA964 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DA9AC } else { 0x800DA974 };
            }
            0x800DA974 => {
                cyc += 2;
                cur_pc = 0x800DAA3C;
            }
            0x800DA97C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DA99C } else { 0x800DA998 };
            }
            0x800DA998 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DA99C;
            }
            0x800DA99C => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DAA3C } else { 0x800DA9AC };
            }
            0x800DA9AC => {
                cyc += 11;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800DA9DC } else { 0x800DA9D8 };
            }
            0x800DA9D8 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800DA9DC;
            }
            0x800DA9DC => {
                cyc += 2;
                p.r[31] = 0x800DA9E4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800DA9E4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DAA10 } else { 0x800DA9F0 };
            }
            0x800DA9F0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000070));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.r[4] = p.r8(p.r[16]) as u32;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000FF;
                cur_pc = 0x800DAA2C;
            }
            0x800DAA10 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000006C));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[3]);
                p.r[4] = p.r8(p.r[16]) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800DAA2C;
            }
            0x800DAA2C => {
                cyc += 4;
                p.r[7] = 0x000000FF;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DAA3C;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DAA3C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000031;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DAAB4 } else { 0x800DAA54 };
            }
            0x800DAA54 => {
                cyc += 2;
                p.r[31] = 0x800DAA5C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800DAA5C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DAA7C } else { 0x800DAA78 };
            }
            0x800DAA78 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DAA78); return;
            }
            0x800DAA7C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DAA94 } else { 0x800DAA88 };
            }
            0x800DAA88 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DAA94 } else { 0x800DAA90 };
            }
            0x800DAA90 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DAA90); return;
            }
            0x800DAA94 => {
                cyc += 8;
                p.r[4] = p.hi;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[3] as u16);
                cur_pc = 0x800DAAB4;
            }
            0x800DAAB4 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DAAEC } else { 0x800DAAD8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800daad8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DAAD8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x800DAAEC;
            }
            0x800DAAEC => {
                cyc += 6;
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAB14 } else { 0x800DAB04 };
            }
            0x800DAB04 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                cur_pc = 0x800DAB14;
            }
            0x800DAB14 => {
                cyc += 10;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[17]);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800DAB44 } else { 0x800DAB3C };
            }
            0x800DAB3C => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00001000);
                p.r[2] = p.r[17].wrapping_sub(p.r[4]);
                cur_pc = 0x800DAB44;
            }
            0x800DAB44 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DAB54 } else { 0x800DAB50 };
            }
            0x800DAB50 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF000);
                cur_pc = 0x800DAB54;
            }
            0x800DAB54 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[17]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAB68 } else { 0x800DAB64 };
            }
            0x800DAB64 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DAB68;
            }
            0x800DAB68 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DAB88 } else { 0x800DAB7C };
            }
            0x800DAB7C => {
                cyc += 3;
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[17] as u16);
                cur_pc = 0x800DABB4;
            }
            0x800DAB88 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DABA0 } else { 0x800DAB90 };
            }
            0x800DAB90 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800DABB0;
            }
            0x800DABA0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DABB0;
            }
            0x800DABB0 => {
                cyc += 1;
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                cur_pc = 0x800DABB4;
            }
            0x800DABB4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000029;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DABE4 } else { 0x800DABCC };
            }
            0x800DABCC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000031;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DAC40; return; }
                cur_pc = 0x800DABE4;
            }
            0x800DABE4 => {
                cyc += 2;
                p.r[31] = 0x800DABEC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800DABEC => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 15) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DAC0C } else { 0x800DAC08 };
            }
            0x800DAC08 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DAC08); return;
            }
            0x800DAC0C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DAC24 } else { 0x800DAC18 };
            }
            0x800DAC18 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DAC24 } else { 0x800DAC20 };
            }
            0x800DAC20 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DAC20); return;
            }
            0x800DAC24 => {
                cyc += 7;
                p.r[3] = p.hi;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[5].wrapping_add(0x000000A0), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800DAC40; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dac40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DAC40 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DAC78 } else { 0x800DAC64 };
            }
            0x800DAC64 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                cur_pc = 0x800DAC78;
            }
            0x800DAC78 => {
                cyc += 6;
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DACA0 } else { 0x800DAC90 };
            }
            0x800DAC90 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                cur_pc = 0x800DACA0;
            }
            0x800DACA0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000033;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB0D8; return; }
                cur_pc = 0x800DACB8;
            }
            0x800DACB8 => {
                cyc += 11;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800DACE8 } else { 0x800DACE4 };
            }
            0x800DACE4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800DACE8;
            }
            0x800DACE8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DACF8 } else { 0x800DACF4 };
            }
            0x800DACF4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DACF8;
            }
            0x800DACF8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAD08 } else { 0x800DAD04 };
            }
            0x800DAD04 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DAD08;
            }
            0x800DAD08 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DAD44 } else { 0x800DAD14 };
            }
            0x800DAD14 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAD30 } else { 0x800DAD2C };
            }
            0x800DAD2C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAD30;
            }
            0x800DAD30 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DADF0; return; }
                cur_pc = 0x800DAD3C;
            }
            0x800DAD3C => {
                cyc += 2;
                cur_pc = 0x800DAD6C;
            }
            0x800DAD44 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAD60 } else { 0x800DAD5C };
            }
            0x800DAD5C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAD60;
            }
            0x800DAD60 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DADF0; return; }
                cur_pc = 0x800DAD6C;
            }
            0x800DAD6C => {
                cyc += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAD90 } else { 0x800DAD8C };
            }
            0x800DAD8C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAD90;
            }
            0x800DAD90 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DADA0 } else { 0x800DAD9C };
            }
            0x800DAD9C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DADA0;
            }
            0x800DADA0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DADBC } else { 0x800DADAC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dadac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DADAC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DADCC;
            }
            0x800DADBC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DADCC;
            }
            0x800DADCC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DADD8 } else { 0x800DADD4 };
            }
            0x800DADD4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DADD8;
            }
            0x800DADD8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DAE20 } else { 0x800DADE8 };
            }
            0x800DADE8 => {
                cyc += 2;
                cur_pc = 0x800DAE88;
            }
            0x800DADF0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAE10 } else { 0x800DAE0C };
            }
            0x800DAE0C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DAE10;
            }
            0x800DAE10 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DAE88 } else { 0x800DAE20 };
            }
            0x800DAE20 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[4] == p.r[2];
                cur_pc = if b_taken { 0x800DAE78 } else { 0x800DAE3C };
            }
            0x800DAE3C => {
                cyc += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r8(p.r[16]) as u32;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DAE78;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DAE78 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x800DAE88;
            }
            0x800DAE88 => {
                cyc += 7;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB06C; return; }
                cur_pc = 0x800DAEA4;
            }
            0x800DAEA4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB06C; return; }
                cur_pc = 0x800DAEB8;
            }
            0x800DAEB8 => {
                cyc += 11;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAEE8 } else { 0x800DAEE4 };
            }
            0x800DAEE4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800DAEE8;
            }
            0x800DAEE8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAEF8 } else { 0x800DAEF4 };
            }
            0x800DAEF4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAEF8;
            }
            0x800DAEF8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAF08 } else { 0x800DAF04 };
            }
            0x800DAF04 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DAF08;
            }
            0x800DAF08 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DAF44; return; }
                cur_pc = 0x800DAF14;
            }
            0x800DAF14 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAF30 } else { 0x800DAF2C };
            }
            0x800DAF2C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAF30;
            }
            0x800DAF30 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DAFF4 } else { 0x800DAF3C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800daf3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DAF3C => {
                cyc += 2;
                cur_pc = 0x800DAF6C;
            }
            0x800DAF44 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAF60 } else { 0x800DAF5C };
            }
            0x800DAF5C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAF60;
            }
            0x800DAF60 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DAFF4 } else { 0x800DAF6C };
            }
            0x800DAF6C => {
                cyc += 9;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAF94 } else { 0x800DAF90 };
            }
            0x800DAF90 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAF94;
            }
            0x800DAF94 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAFA4 } else { 0x800DAFA0 };
            }
            0x800DAFA0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DAFA4;
            }
            0x800DAFA4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DAFC0 } else { 0x800DAFB0 };
            }
            0x800DAFB0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DAFD0;
            }
            0x800DAFC0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DAFD0;
            }
            0x800DAFD0 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DAFDC } else { 0x800DAFD8 };
            }
            0x800DAFD8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DAFDC;
            }
            0x800DAFDC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB03C } else { 0x800DAFEC };
            }
            0x800DAFEC => {
                cyc += 2;
                cur_pc = 0x800DB028;
            }
            0x800DAFF4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB018 } else { 0x800DB014 };
            }
            0x800DB014 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DB018;
            }
            0x800DB018 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB03C } else { 0x800DB028 };
            }
            0x800DB028 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[16]) as u32;
                p.r[5] = 0x00000001;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DB03C;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800DB03C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[5] = p.r[19];
                p.r[6] = 0x00000050;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DB05C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800DB05C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r[18];
                cur_pc = 0x800DB06C;
            }
            0x800DB06C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20];
                cur_pc = if b_taken { 0x800DB08C } else { 0x800DB074 };
            }
            0x800DB074 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0x00000400;
                p.r[6] = 0x00000046;
                p.cycles = cyc; p.pc = 0x800DB0C0; return;
            }
            0x800DB08C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DB0AC } else { 0x800DB094 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db094(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DB094 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0xFFFFFC00;
                p.r[6] = 0x00000046;
                cur_pc = 0x800DB0C0;
            }
            0x800DB0AC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000005A;
                cur_pc = 0x800DB0C0;
            }
            0x800DB0C0 => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DB0CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800DB0CC => {
                cyc += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                cur_pc = 0x800DB0D8;
            }
            0x800DB0D8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB0EC;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DB0EC => {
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
            0x800DB110 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[2] = p.r8(p.r[17]) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[30] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = 0x0000000F;
                let b_taken = p.r[3] != p.r[2];
                p.r[21] = 0x00000000;
                cur_pc = if b_taken { 0x800DB200 } else { 0x800DB164 };
            }
            0x800DB164 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = 0x00000DAF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DB190 } else { 0x800DB17C };
            }
            0x800DB17C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000C);
                cur_pc = 0x800DB1A4;
            }
            0x800DB190 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000020);
                cur_pc = 0x800DB1A4;
            }
            0x800DB1A4 => {
                cyc += 4;
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DB1B4;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800DB1B4 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000400;
                cur_pc = if b_taken { 0x800DB1DC } else { 0x800DB1D8 };
            }
            0x800DB1D8 => {
                cyc += 1;
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                cur_pc = 0x800DB1DC;
            }
            0x800DB1DC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DB200 } else { 0x800DB1EC };
            }
            0x800DB1EC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB200;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DB200 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000003D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB454; return; }
                cur_pc = 0x800DB218;
            }
            0x800DB218 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0x00000063;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DB2E8 } else { 0x800DB23C };
            }
            0x800DB23C => {
                cyc += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = 0x80080000;
                p.r[16] = 0x80080081;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[31] = 0x800DB268;
                p.r[4] = p.r[4] << 2;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800DB268 => {
                cyc += 24;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DB2C8;
                p.r[4] = p.r[4] << 2;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800DB2C8 => {
                cyc += 8;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[16]);
                p.cycles = cyc; p.pc = 0x800DB3D0; return;
            }
            0x800DB2E8 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[18] = 0x80080000;
                p.r[18] = 0x80080081;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[31] = 0x800DB314;
                p.r[4] = p.r[4] << 2;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800DB314 => {
                cyc += 15;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[18]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800DB350;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800DB350 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB3F8; return; }
                cur_pc = 0x800DB35C;
            }
            0x800DB35C => {
                cyc += 2;
                p.r[31] = 0x800DB364;
                p.r[4] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db364(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DB364 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB3F8 } else { 0x800DB36C };
            }
            0x800DB36C => {
                cyc += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = 0x000000F0;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DB380;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800DB380 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x800DB3F8 } else { 0x800DB390 };
            }
            0x800DB390 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DB3B8;
                p.r[4] = p.r[4] << 2;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800DB3B8 => {
                cyc += 6;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                cur_pc = 0x800DB3D0;
            }
            0x800DB3D0 => {
                cyc += 10;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[4] as u16);
                cur_pc = 0x800DB3F8;
            }
            0x800DB3F8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB40C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800DB40C => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[7] = 0x00000555;
                p.r[31] = 0x800DB424;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DB424 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DB430;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801113F4; return;
            }
            0x800DB430 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[7] = 0x00000555;
                p.r[31] = 0x800DB448;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DB448 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DB454;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801113F4; return;
            }
            0x800DB454 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB474 } else { 0x800DB464 };
            }
            0x800DB464 => {
                cyc += 2;
                p.r[31] = 0x800DB46C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800DA5B4; return;
            }
            0x800DB46C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DB640; return;
            }
            0x800DB474 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000033;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB640; return; }
                cur_pc = 0x800DB48C;
            }
            0x800DB48C => {
                cyc += 11;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB4BC } else { 0x800DB4B8 };
            }
            0x800DB4B8 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800DB4BC;
            }
            0x800DB4BC => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB4CC } else { 0x800DB4C8 };
            }
            0x800DB4C8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DB4CC;
            }
            0x800DB4CC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB4DC } else { 0x800DB4D8 };
            }
            0x800DB4D8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DB4DC;
            }
            0x800DB4DC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB518; return; }
                cur_pc = 0x800DB4E8;
            }
            0x800DB4E8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB504; return; }
                cur_pc = 0x800DB500;
            }
            0x800DB500 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800DB504; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db504(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DB504 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB5C4 } else { 0x800DB510 };
            }
            0x800DB510 => {
                cyc += 2;
                cur_pc = 0x800DB540;
            }
            0x800DB518 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB534 } else { 0x800DB530 };
            }
            0x800DB530 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DB534;
            }
            0x800DB534 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB5C4 } else { 0x800DB540 };
            }
            0x800DB540 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB564 } else { 0x800DB560 };
            }
            0x800DB560 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DB564;
            }
            0x800DB564 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB574 } else { 0x800DB570 };
            }
            0x800DB570 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DB574;
            }
            0x800DB574 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB590 } else { 0x800DB580 };
            }
            0x800DB580 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DB5A0;
            }
            0x800DB590 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800DB5A0;
            }
            0x800DB5A0 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB5AC } else { 0x800DB5A8 };
            }
            0x800DB5A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DB5AC;
            }
            0x800DB5AC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB5F4 } else { 0x800DB5BC };
            }
            0x800DB5BC => {
                cyc += 2;
                cur_pc = 0x800DB640;
            }
            0x800DB5C4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DB5E4 } else { 0x800DB5E0 };
            }
            0x800DB5E0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800DB5E4;
            }
            0x800DB5E4 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DB640 } else { 0x800DB5F4 };
            }
            0x800DB5F4 => {
                cyc += 19;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DB640;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D8A7C; return;
            }
            0x800DB640 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800DB670 } else { 0x800DB654 };
            }
            0x800DB654 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800DC2CC; return;
            }
            0x800DB670 => {
                cyc += 14;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB6B4; return; }
                cur_pc = 0x800DB6A8;
            }
            0x800DB6A8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.cycles = cyc; p.pc = 0x800DB6B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db6b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DB6B4 => {
                cyc += 1;
                p.r[2] = 0x00000096;
                cur_pc = 0x800DB6B8;
            }
            0x800DB6B8 => {
                cyc += 6;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800DB6D0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800DB6D0 => {
                cyc += 43;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000003D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DB79C } else { 0x800DB77C };
            }
            0x800DB77C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 76 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000004B;
                cur_pc = if b_taken { 0x800DB79C } else { 0x800DB798 };
            }
            0x800DB798 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x800DB79C;
            }
            0x800DB79C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DB7E8 } else { 0x800DB7B8 };
            }
            0x800DB7B8 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[3]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                p.w16(p.r[17].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[23] = 0x00000000;
                cur_pc = 0x800DB820;
            }
            0x800DB7E8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[23] = 0x00000000;
                cur_pc = if b_taken { 0x800DB820 } else { 0x800DB7FC };
            }
            0x800DB7FC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000046), 0u32 as u16);
                p.r[23] = 0x00000000;
                cur_pc = 0x800DB820;
            }
            0x800DB820 => {
                cyc += 2;
                p.r[20] = 0x00000001;
                p.r[22] = p.r[29].wrapping_add(0x00000048);
                cur_pc = 0x800DB828;
            }
            0x800DB828 => {
                cyc += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[9] = p.lo;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = ((p.r[9] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.op_mult(p.r[4], p.r[20]);
                p.r[2] = ((p.r[5] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[9] = p.lo;
                p.r[3] = ((p.r[9] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DB8E0 } else { 0x800DB8CC };
            }
            0x800DB8CC => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x0000000F;
                cur_pc = 0x800DB8F0;
            }
            0x800DB8E0 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000008;
                cur_pc = 0x800DB8F0;
            }
            0x800DB8F0 => {
                cyc += 5;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DB904;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D6FD8; return;
            }
            0x800DB904 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB9DC; return; }
                cur_pc = 0x800DB920;
            }
            0x800DB920 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000033;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB9DC; return; }
                cur_pc = 0x800DB938;
            }
            0x800DB938 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB9DC; return; }
                cur_pc = 0x800DB954;
            }
            0x800DB954 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800DB9DC; return; }
                cur_pc = 0x800DB968;
            }
            0x800DB968 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x800DB974;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800DB974 => {
                cyc += 2;
                p.r[31] = 0x800DB97C;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x800DB97C => {
                cyc += 3;
                p.r[18] = p.r[2];
                let b_taken = (p.r[18] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB9DC; return; }
                cur_pc = 0x800DB988;
            }
            0x800DB988 => {
                cyc += 1;
                p.r[19] = 0x00000090;
                cur_pc = 0x800DB98C;
            }
            0x800DB98C => {
                cyc += 2;
                p.r[31] = 0x800DB994;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800DB994 => {
                cyc += 2;
                p.r[31] = 0x800DB99C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db99c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DB99C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x800DB9CC } else { 0x800DB9AC };
            }
            0x800DB9AC => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                cur_pc = if b_taken { 0x800DB9CC } else { 0x800DB9B4 };
            }
            0x800DB9B4 => {
                cyc += 2;
                p.r[31] = 0x800DB9BC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800DB9BC => {
                cyc += 4;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[23] = 0x00000001;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x000007D6), p.r[3] as u16);
                cur_pc = 0x800DB9CC;
            }
            0x800DB9CC => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB98C; return; }
                cur_pc = 0x800DB9DC;
            }
            0x800DB9DC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800DB9F8 } else { 0x800DB9F4 };
            }
            0x800DB9F4 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x800DB9F8;
            }
            0x800DB9F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[20] & 0x1;
                cur_pc = if b_taken { 0x800DBA10 } else { 0x800DBA08 };
            }
            0x800DBA08 => {
                cyc += 2;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r[20] & 0x1;
                cur_pc = 0x800DBA10;
            }
            0x800DBA10 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBBF4; return; }
                cur_pc = 0x800DBA18;
            }
            0x800DBA18 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBBF4; return; }
                cur_pc = 0x800DBA28;
            }
            0x800DBA28 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[7] = p.r[17].wrapping_add(0x0000000C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DBA48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150A74; return;
            }
            0x800DBA48 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[21] = p.r[2];
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800DBA84 } else { 0x800DBA5C };
            }
            0x800DBA5C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800DBA84 } else { 0x800DBA80 };
            }
            0x800DBA80 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x800DBA84;
            }
            0x800DBA84 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000CE5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DBB54 } else { 0x800DBA9C };
            }
            0x800DBA9C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DBB54 } else { 0x800DBAB4 };
            }
            0x800DBAB4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x0000029B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DBB54 } else { 0x800DBACC };
            }
            0x800DBACC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x0000029C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DBB54 } else { 0x800DBAE4 };
            }
            0x800DBAE4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DBB1C } else { 0x800DBB00 };
            }
            0x800DBB00 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 441 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DBB54 } else { 0x800DBB1C };
            }
            0x800DBB1C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBB58; return; }
                cur_pc = 0x800DBB38;
            }
            0x800DBB38 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3510 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBB58; return; }
                cur_pc = 0x800DBB54;
            }
            0x800DBB54 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.cycles = cyc; p.pc = 0x800DBB58; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbb58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DBB58 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000031;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DBBAC } else { 0x800DBB70 };
            }
            0x800DBB70 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DBBA8 } else { 0x800DBB8C };
            }
            0x800DBB8C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 511 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DBBAC } else { 0x800DBBA8 };
            }
            0x800DBBA8 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x800DBBAC;
            }
            0x800DBBAC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800DBBF4 } else { 0x800DBBBC };
            }
            0x800DBBBC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000033;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DBBF4 } else { 0x800DBBD4 };
            }
            0x800DBBD4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x800DBBF4 } else { 0x800DBBF0 };
            }
            0x800DBBF0 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x800DBBF4;
            }
            0x800DBBF4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DC098; return; }
                cur_pc = 0x800DBC04;
            }
            0x800DBC04 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBDEC; return; }
                cur_pc = 0x800DBC24;
            }
            0x800DBC24 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[30];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF94; return; }
                cur_pc = 0x800DBC38;
            }
            0x800DBC38 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000E;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBCCC; return; }
                cur_pc = 0x800DBC50;
            }
            0x800DBC50 => {
                cyc += 2;
                p.r[31] = 0x800DBC58;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800DBC58 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DBC88 } else { 0x800DBC60 };
            }
            0x800DBC60 => {
                cyc += 2;
                p.r[31] = 0x800DBC68;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800DBC68 => {
                cyc += 2;
                p.r[31] = 0x800DBC70;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DBC70 => {
                cyc += 2;
                p.r[31] = 0x800DBC78;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800DBC78 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800DBCA4;
            }
            0x800DBC88 => {
                cyc += 2;
                p.r[31] = 0x800DBC90;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800DBC90 => {
                cyc += 2;
                p.r[31] = 0x800DBC98;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DBC98 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x800DBCA4;
            }
            0x800DBCA4 => {
                cyc += 2;
                p.r[31] = 0x800DBCAC;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DBCAC => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x800DBCB8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x800DBCB8 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x800DBCC4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbcc4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DBCC4 => {
                cyc += 2;
                cur_pc = 0x800DBD40;
            }
            0x800DBCCC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000003D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[22];
                cur_pc = if b_taken { 0x800DBD2C } else { 0x800DBCE4 };
            }
            0x800DBCE4 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DBCF0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111B20; return;
            }
            0x800DBCF0 => {
                cyc += 2;
                p.r[16] = 0x00000000;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = 0x800DBCF8;
            }
            0x800DBCF8 => {
                cyc += 4;
                p.r[5] = 0x000000A4;
                p.r[6] = 0x000000A4;
                p.r[31] = 0x800DBD08;
                p.r[7] = 0x000000A4;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DBD08 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DBD14;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801113F4; return;
            }
            0x800DBD14 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DBCF8 } else { 0x800DBD24 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800DBD24 => {
                cyc += 2;
                cur_pc = 0x800DBD40;
            }
            0x800DBD2C => {
                cyc += 2;
                p.r[31] = 0x800DBD34;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800DBD34 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x800DBD40;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x800DBD40 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF90; return; }
                cur_pc = 0x800DBD58;
            }
            0x800DBD58 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800DBD80;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800DBD80 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DBD8C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800DBD8C => {
                cyc += 11;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF84; return; }
                cur_pc = 0x800DBDB8;
            }
            0x800DBDB8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = if (p.r[2] as i32) < 6000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF84; return; }
                cur_pc = 0x800DBDCC;
            }
            0x800DBDCC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBDD8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x800DBDD8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DBF84; return;
            }
            0x800DBDEC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000E;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBE80; return; }
                cur_pc = 0x800DBE04;
            }
            0x800DBE04 => {
                cyc += 2;
                p.r[31] = 0x800DBE0C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800DBE0C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                if b_taken { p.cycles = cyc; p.pc = 0x800DBE3C; return; }
                cur_pc = 0x800DBE14;
            }
            0x800DBE14 => {
                cyc += 2;
                p.r[31] = 0x800DBE1C;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800DBE1C => {
                cyc += 2;
                p.r[31] = 0x800DBE24;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DBE24 => {
                cyc += 2;
                p.r[31] = 0x800DBE2C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800DBE2C => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x800DBE58; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbe3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DBE3C => {
                cyc += 2;
                p.r[31] = 0x800DBE44;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800DBE44 => {
                cyc += 2;
                p.r[31] = 0x800DBE4C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DBE4C => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x800DBE58;
            }
            0x800DBE58 => {
                cyc += 2;
                p.r[31] = 0x800DBE60;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DBE60 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x800DBE6C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x800DBE6C => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x800DBE78;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800DBE78 => {
                cyc += 2;
                cur_pc = 0x800DBEE4;
            }
            0x800DBE80 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000003D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DBEDC } else { 0x800DBE98 };
            }
            0x800DBE98 => {
                cyc += 2;
                p.r[31] = 0x800DBEA0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111B20; return;
            }
            0x800DBEA0 => {
                cyc += 2;
                p.r[16] = 0x00000000;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = 0x800DBEA8;
            }
            0x800DBEA8 => {
                cyc += 4;
                p.r[5] = 0x000000A4;
                p.r[6] = 0x000000A4;
                p.r[31] = 0x800DBEB8;
                p.r[7] = 0x000000A4;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DBEB8 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DBEC4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801113F4; return;
            }
            0x800DBEC4 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DBEA8 } else { 0x800DBED4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800DBED4 => {
                cyc += 2;
                cur_pc = 0x800DBEE4;
            }
            0x800DBEDC => {
                cyc += 2;
                p.r[31] = 0x800DBEE4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800DBEE4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF90; return; }
                cur_pc = 0x800DBEFC;
            }
            0x800DBEFC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800DBF0C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800DBF0C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800DBF1C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800DBF1C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DBF6C } else { 0x800DBF38 };
            }
            0x800DBF38 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 521 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DBF6C } else { 0x800DBF54 };
            }
            0x800DBF54 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBF60;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x800DBF60 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x800DBF6C;
            }
            0x800DBF6C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000BBD;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DBF90; return; }
                cur_pc = 0x800DBF84;
            }
            0x800DBF84 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBF90;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010C020; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbf90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DBF90 => {
                cyc += 1;
                p.r[4] = p.r[30];
                cur_pc = 0x800DBF94;
            }
            0x800DBF94 => {
                cyc += 2;
                p.r[31] = 0x800DBF9C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800DBF9C => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[20] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800DBFD0 } else { 0x800DBFA4 };
            }
            0x800DBFA4 => {
                cyc += 11;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DC00C; return;
            }
            0x800DBFD0 => {
                cyc += 15;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r16(p.r[21].wrapping_add(0x0000000C)) as u32;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800DC00C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

