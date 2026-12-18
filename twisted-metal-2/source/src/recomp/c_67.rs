// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801394BC {
        if v_pc >= 0x80138B58 && v_pc <= 0x80138C74 { f_80138b58(p); return; }
        if v_pc >= 0x80138C80 && v_pc <= 0x80138D80 { f_80138c80(p); return; }
        if v_pc >= 0x80138D98 && v_pc <= 0x80138EA8 { f_80138d98(p); return; }
        if v_pc >= 0x80138EE4 && v_pc <= 0x80138FF0 { f_80138ee4(p); return; }
        if v_pc >= 0x80139008 && v_pc <= 0x80139198 { f_80139008(p); return; }
        if v_pc >= 0x801391A0 && v_pc <= 0x80139264 { f_801391a0(p); return; }
        if v_pc >= 0x8013926C && v_pc <= 0x80139348 { f_8013926c(p); return; }
        if v_pc >= 0x80139374 && v_pc <= 0x801394B4 { f_80139374(p); return; }
    } else {
        if v_pc >= 0x801394BC && v_pc <= 0x80139614 { f_801394bc(p); return; }
        if v_pc >= 0x80139624 && v_pc <= 0x801397CC { f_80139624(p); return; }
        if v_pc >= 0x801397DC && v_pc <= 0x80139A38 { f_801397dc(p); return; }
        if v_pc >= 0x80139A48 && v_pc <= 0x80139CE4 { f_80139a48(p); return; }
        if v_pc >= 0x80139CEC && v_pc <= 0x80139E20 { f_80139cec(p); return; }
        if v_pc >= 0x80139E2C && v_pc <= 0x80139F20 { f_80139e2c(p); return; }
        if v_pc >= 0x80139F48 && v_pc <= 0x8013A1C8 { f_80139f48(p); return; }
        if v_pc >= 0x8013A1D0 && v_pc <= 0x8013A314 { f_8013a1d0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80138b58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138B58 => {
                p.cycles += 4;
                                p.r[15] = p.r[14] & 0x1;
                let b_taken = p.r[15] == 0u32;
                p.pc = if b_taken { 0x801391FC } else { 0x80138B68 };
                if b_taken { return; }
            }
            0x80138B68 => {
                p.cycles += 3;
                p.r[24] = p.r[14] & p.r[16];
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[24]);
                p.pc = if b_taken { 0x801391FC } else { 0x80138B74 };
                if b_taken { return; }
            }
            0x80138B74 => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138B78;
            }
            0x80138B78 => {
                p.cycles += 7;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFDF);
                p.r[15] = p.r[25] & p.r[1];
                p.r[14] = p.r[15] | 0x20;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801391FC } else { 0x80138B94 };
                if b_taken { return; }
            }
            0x80138B94 => {
                p.cycles += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138B98;
            }
            0x80138B98 => {
                p.cycles += 7;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[25] = p.r[24] & p.r[17];
                p.r[15] = p.r[25] | 0x40;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[15]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000000)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.pc = if b_taken { 0x801391FC } else { 0x80138BB4 };
                if b_taken { return; }
            }
            0x80138BB4 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138BB8;
            }
            0x80138BB8 => {
                p.cycles += 7;
                p.r[1] = 0u32.wrapping_add(0xFFFFFF7F);
                p.r[24] = p.r[14] & p.r[1];
                p.r[25] = p.r[24] | 0x80;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801391FC } else { 0x80138BD4 };
                if b_taken { return; }
            }
            0x80138BD4 => {
                p.cycles += 7;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[24] = p.r[14] << 25;
                p.r[25] = p.r[24] >> 31;
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[25] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x80138BFC } else { 0x80138BF0 };
            }
            0x80138BF0 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80138C04 } else { 0x80138BFC };
            }
            0x80138BFC => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = 0x80138C04;
            }
            0x80138C04 => {
                p.cycles += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[15] << 26;
                p.r[24] = p.r[14] >> 31;
                let b_taken = p.r[24] == 0u32;
                p.pc = if b_taken { 0x80138C24 } else { 0x80138C1C };
            }
            0x80138C1C => {
                p.cycles += 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x80138C24;
            }
            0x80138C24 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138C3C } else { 0x80138C2C };
            }
            0x80138C2C => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[18] as u8);
                p.pc = if b_taken { 0x80138CA8 } else { 0x80138C38 };
                if b_taken { return; }
            }
            0x80138C38 => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138C3C;
            }
            0x80138C3C => {
                p.cycles += 5;
                                p.r[15] = p.r[25] << 30;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138CAC } else { 0x80138C50 };
                if b_taken { return; }
            }
            0x80138C50 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[19] as u8);
                p.pc = if b_taken { 0x80138CA8 } else { 0x80138C58 };
                if b_taken { return; }
            }
            0x80138C58 => {
                p.cycles += 7;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[15] = p.r[25] << 25;
                p.r[14] = p.r[15] >> 31;
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[14] == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x80138C80 } else { 0x80138C74 };
                if b_taken { return; }
            }
            0x80138C74 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80138C88 } else { 0x80138C80 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138c80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138C80 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = 0x80138C88;
            }
            0x80138C88 => {
                p.cycles += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] << 26;
                p.r[15] = p.r[25] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.pc = if b_taken { 0x80138CA4 } else { 0x80138CA0 };
            }
            0x80138CA0 => {
                p.cycles += 1;
                p.r[3] = p.r[3] & 0xFFFF;
                p.pc = 0x80138CA4;
            }
            0x80138CA4 => {
                p.cycles += 1;
                p.w8(p.r[29].wrapping_add(0x00000055), 0u32 as u8);
                p.pc = 0x80138CA8;
            }
            0x80138CA8 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138CAC;
            }
            0x80138CAC => {
                p.cycles += 5;
                                p.r[24] = p.r[14] << 27;
                p.r[25] = p.r[24] >> 31;
                let b_taken = p.r[25] != 0u32;
                p.pc = if b_taken { 0x80138D04 } else { 0x80138CC0 };
            }
            0x80138CC0 => {
                p.cycles += 4;
                p.r[15] = p.r[14] << 28;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138CF0 } else { 0x80138CD0 };
            }
            0x80138CD0 => {
                p.cycles += 5;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[14] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                let b_taken = p.r[14] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138CF0 } else { 0x80138CE4 };
            }
            0x80138CE4 => {
                p.cycles += 3;
                p.r[15] = p.r[25].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[15]);
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138CF0;
            }
            0x80138CF0 => {
                p.cycles += 3;
                                let b_taken = (p.r[24] as i32) > 0;
                p.pc = if b_taken { 0x80138D04 } else { 0x80138CFC };
            }
            0x80138CFC => {
                p.cycles += 2;
                p.r[14] = 0u32.wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                p.pc = 0x80138D04;
            }
            0x80138D04 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000000A);
                p.pc = if b_taken { 0x80138D30 } else { 0x80138D0C };
            }
            0x80138D0C => {
                p.cycles += 9;
                p.op_divu(p.r[3], p.r[1]);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[25] = p.hi;
                p.r[15] = p.r[25].wrapping_add(0x00000030);
                p.r[3] = p.lo;
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[15] as u8);
                let b_taken = p.r[3] != 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000000A);
                p.pc = if b_taken { 0x80138D0C } else { 0x80138D30 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138D30 => {
                p.cycles += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[1] = if (p.r[6] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[25] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                p.pc = if b_taken { 0x80138D60 } else { 0x80138D44 };
            }
            0x80138D44 => {
                p.cycles += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80138D44 } else { 0x80138D5C };
                if p.cycles >= p.next_event { return; }
            }
            0x80138D5C => {
                p.cycles += 1;
                p.r[25] = (p.r8(p.r[29].wrapping_add(0x00000055)) as i8 as i32) as u32;
                p.pc = 0x80138D60;
            }
            0x80138D60 => {
                p.cycles += 3;
                                let b_taken = p.r[25] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x80138D6C };
                if b_taken { return; }
            }
            0x80138D6C => {
                p.cycles += 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[25] as u8);
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801392E4 } else { 0x80138D7C };
                if b_taken { return; }
            }
            0x80138D7C => {
                p.cycles += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138D80;
            }
            0x80138D80 => {
                p.cycles += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[14] = p.r[24] << 25;
                p.r[25] = p.r[14] >> 31;
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[25] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x80138DA4 } else { 0x80138D98 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138d98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138D98 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80138DAC } else { 0x80138DA4 };
            }
            0x80138DA4 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = 0x80138DAC;
            }
            0x80138DAC => {
                p.cycles += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] << 26;
                p.r[14] = p.r[24] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138DCC } else { 0x80138DC4 };
            }
            0x80138DC4 => {
                p.cycles += 2;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138DCC;
            }
            0x80138DCC => {
                p.cycles += 5;
                                p.r[15] = p.r[25] << 27;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] != 0u32;
                p.pc = if b_taken { 0x80138E14 } else { 0x80138DE0 };
            }
            0x80138DE0 => {
                p.cycles += 4;
                p.r[14] = p.r[25] << 28;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138E00 } else { 0x80138DF0 };
            }
            0x80138DF0 => {
                p.cycles += 4;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000058));
                                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[24]);
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138E00;
            }
            0x80138E00 => {
                p.cycles += 3;
                                let b_taken = (p.r[25] as i32) > 0;
                p.pc = if b_taken { 0x80138E14 } else { 0x80138E0C };
            }
            0x80138E0C => {
                p.cycles += 2;
                p.r[14] = 0u32.wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                p.pc = 0x80138E14;
            }
            0x80138E14 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138E3C } else { 0x80138E1C };
            }
            0x80138E1C => {
                p.cycles += 7;
                p.r[15] = p.r[3] & 0x7;
                p.r[24] = p.r[15].wrapping_add(0x00000030);
                p.r[3] = p.r[3] >> 3;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[24] as u8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80138E1C } else { 0x80138E38 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138E38 => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138E3C;
            }
            0x80138E3C => {
                p.cycles += 5;
                                p.r[14] = p.r[25] << 29;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138E78 } else { 0x80138E50 };
            }
            0x80138E50 => {
                p.cycles += 2;
                let b_taken = p.r[6] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138E78 } else { 0x80138E58 };
            }
            0x80138E58 => {
                p.cycles += 4;
                p.r[24] = (p.r8(p.r[7].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[11] == p.r[24];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138E78 } else { 0x80138E68 };
            }
            0x80138E68 => {
                p.cycles += 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[11] as u8);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138E78;
            }
            0x80138E78 => {
                p.cycles += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[25] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x80138E88 };
                if b_taken { return; }
            }
            0x80138E88 => {
                p.cycles += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80138E88 } else { 0x80138EA0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138EA0 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x80138EA8 };
                if b_taken { return; }
            }
            0x80138EA8 => {
                p.cycles += 15;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] & p.r[17];
                p.r[25] = p.r[24] | 0x40;
                p.r[14] = p.r[25] << 25;
                p.r[15] = p.r[14] >> 31;
                p.r[24] = p.r[25] >> 4;
                p.r[14] = p.r[15] ^ p.r[24];
                p.r[15] = p.r[14] << 31;
                p.r[24] = p.r[15] >> 27;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[14] = p.r[24] ^ p.r[25];
                p.r[15] = 0u32.wrapping_add(0x00000008);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[15]);
                p.pc = 0x80138EE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138ee4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138EE4 => {
                p.cycles += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x00004978);
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x80138F10 } else { 0x80138EFC };
            }
            0x80138EFC => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = 0x80138F00;
            }
            0x80138F00 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000498C);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[9] = p.r[25].wrapping_add(p.r[10]);
                p.pc = 0x80138F10;
            }
            0x80138F10 => {
                p.cycles += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[14] << 25;
                p.r[24] = p.r[15] >> 31;
                let b_taken = p.r[24] == 0u32;
                p.pc = if b_taken { 0x80138F34 } else { 0x80138F28 };
            }
            0x80138F28 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80138F3C } else { 0x80138F34 };
            }
            0x80138F34 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = 0x80138F3C;
            }
            0x80138F3C => {
                p.cycles += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[25] << 26;
                p.r[15] = p.r[14] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138F5C } else { 0x80138F54 };
            }
            0x80138F54 => {
                p.cycles += 2;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138F5C;
            }
            0x80138F5C => {
                p.cycles += 5;
                                p.r[25] = p.r[24] << 27;
                p.r[14] = p.r[25] >> 31;
                let b_taken = p.r[14] != 0u32;
                p.pc = if b_taken { 0x80138FB4 } else { 0x80138F70 };
            }
            0x80138F70 => {
                p.cycles += 4;
                p.r[15] = p.r[24] << 28;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138FA0 } else { 0x80138F80 };
            }
            0x80138F80 => {
                p.cycles += 5;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[15] = p.r[24] << 29;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[14]);
                p.pc = if b_taken { 0x80138F9C } else { 0x80138F94 };
            }
            0x80138F94 => {
                p.cycles += 2;
                p.r[24] = p.r[14].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[24]);
                p.pc = 0x80138F9C;
            }
            0x80138F9C => {
                p.cycles += 1;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138FA0;
            }
            0x80138FA0 => {
                p.cycles += 3;
                                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x80138FB4 } else { 0x80138FAC };
            }
            0x80138FAC => {
                p.cycles += 2;
                p.r[25] = 0u32.wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                p.pc = 0x80138FB4;
            }
            0x80138FB4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138FE0 } else { 0x80138FBC };
            }
            0x80138FBC => {
                p.cycles += 8;
                p.r[14] = p.r[3] & 0xF;
                p.r[24] = p.r[4].wrapping_add(p.r[14]);
                p.r[15] = (p.r8(p.r[24].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[3] = p.r[3] >> 4;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                let b_taken = p.r[3] != 0u32;
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[15] as u8);
                p.pc = if b_taken { 0x80138FBC } else { 0x80138FDC };
                if p.cycles >= p.next_event { return; }
            }
            0x80138FDC => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138FE0;
            }
            0x80138FE0 => {
                p.cycles += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[25] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x8013900C } else { 0x80138FF0 };
                if b_taken { return; }
            }
            0x80138FF0 => {
                p.cycles += 6;
                p.w8(p.r[7].wrapping_add(0xFFFFFFFF), p.r[11] as u8);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80138FF0 } else { 0x80139008 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139008(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139008 => {
                p.cycles += 1;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x8013900C;
            }
            0x8013900C => {
                p.cycles += 5;
                                p.r[15] = p.r[24] << 29;
                p.r[25] = p.r[15] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x80139020 };
                if b_taken { return; }
            }
            0x80139020 => {
                p.cycles += 6;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[11] as u8);
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x801392E4 } else { 0x80139038 };
                if b_taken { return; }
            }
            0x80139038 => {
                p.cycles += 8;
                p.r[14] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[7] = p.r[29].wrapping_add(0x00000267);
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[14] as u8);
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.r[6] = 0u32.wrapping_add(0x00000001);
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[24].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x801392E4 } else { 0x80139058 };
                if b_taken { return; }
            }
            0x80139058 => {
                p.cycles += 1;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x8013905C;
            }
            0x8013905C => {
                p.cycles += 7;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[14] = p.r[25] << 29;
                p.r[7] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[24] = p.r[14] >> 31;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                let b_taken = p.r[24] == 0u32;
                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x801390A8 } else { 0x80139078 };
            }
            0x80139078 => {
                p.cycles += 5;
                p.r[15] = p.r[25] << 27;
                p.r[6] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] == 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801392E4 } else { 0x8013908C };
                if b_taken { return; }
            }
            0x8013908C => {
                p.cycles += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[1] = if (p.r[24] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x801390A0 };
                if b_taken { return; }
            }
            0x801390A0 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[24].wrapping_add(0u32);
                p.pc = if b_taken { 0x801392E4 } else { 0x801390A8 };
                if b_taken { return; }
            }
            0x801390A8 => {
                p.cycles += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[25] << 27;
                p.r[14] = p.r[15] >> 31;
                let b_taken = p.r[14] != 0u32;
                p.pc = if b_taken { 0x80139104 } else { 0x801390C0 };
            }
            0x801390C0 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.r[31] = 0x801390DC;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.pc = 0x801393F8;
                return;
            }
            0x801390DC => {
                p.cycles += 10;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[11] = 0u32.wrapping_add(0x00000030);
                p.r[13] = 0u32.wrapping_add(0x00000020);
                p.r[31] = 0u32.wrapping_add(0xFFFFFFFE);
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x801392E4 } else { 0x80139104 };
                if b_taken { return; }
            }
            0x80139104 => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80139128;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.pc = 0x80139408;
                return;
            }
            0x80139128 => {
                p.cycles += 9;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[11] = 0u32.wrapping_add(0x00000030);
                p.r[13] = 0u32.wrapping_add(0x00000020);
                let b_taken = p.r[2] == 0u32;
                p.r[31] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x80139154 } else { 0x8013914C };
            }
            0x8013914C => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[6] = p.r[2].wrapping_sub(p.r[7]);
                p.pc = if b_taken { 0x801392E4 } else { 0x80139154 };
                if b_taken { return; }
            }
            0x80139154 => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000005C));
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = if b_taken { 0x801392E8 } else { 0x80139160 };
                if b_taken { return; }
            }
            0x80139160 => {
                p.cycles += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[7] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[25] = p.r[24] << 26;
                p.r[15] = p.r[25] >> 31;
                let b_taken = p.r[15] == 0u32;
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80139180 } else { 0x80139178 };
            }
            0x80139178 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[10] as u16);
                p.pc = if b_taken { 0x8013939C } else { 0x80139180 };
                if b_taken { return; }
            }
            0x80139180 => {
                p.cycles += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[14] << 25;
                p.r[25] = p.r[24] >> 31;
                let b_taken = p.r[25] == 0u32;
                p.pc = if b_taken { 0x801391A0 } else { 0x80139198 };
                if b_taken { return; }
            }
            0x80139198 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[10]);
                p.pc = if b_taken { 0x8013939C } else { 0x801391A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801391a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801391A0 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[10]);
                p.pc = if b_taken { 0x8013939C } else { 0x801391A8 };
                if b_taken { return; }
            }
            0x801391A8 => {
                p.cycles += 1;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = 0x801391AC;
            }
            0x801391AC => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = if b_taken { 0x801391E4 } else { 0x801391B4 };
            }
            0x801391B4 => {
                p.cycles += 11;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = 0u32 == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = if b_taken { 0x801393D8 } else { 0x801391E0 };
                if b_taken { return; }
            }
            0x801391E0 => {
                p.cycles += 1;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = 0x801391E4;
            }
            0x801391E4 => {
                p.cycles += 2;
                                p.r[9] = p.r[15].wrapping_add(p.r[10]);
                p.pc = 0x801391EC;
            }
            0x801391EC => {
                p.cycles += 4;
                p.w8(p.r[9].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013939C } else { 0x801391FC };
                if b_taken { return; }
            }
            0x801391FC => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[23];
                p.r[1] = if (p.r[2] as i32) < 111 { 1 } else { 0 };
                p.pc = if b_taken { 0x80139160 } else { 0x80139204 };
                if b_taken { return; }
            }
            0x80139204 => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000075);
                p.pc = if b_taken { 0x8013928C } else { 0x8013920C };
                if b_taken { return; }
            }
            0x8013920C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[30];
                p.r[1] = if (p.r[2] as i32) < 101 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138BD4 } else { 0x80139214 };
                if b_taken { return; }
            }
            0x80139214 => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000058);
                p.pc = if b_taken { 0x80139250 } else { 0x8013921C };
            }
            0x8013921C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 89 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138EE4 } else { 0x80139224 };
                if b_taken { return; }
            }
            0x80139224 => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000004C);
                p.pc = if b_taken { 0x8013923C } else { 0x8013922C };
            }
            0x8013922C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138BB8 } else { 0x80139234 };
                if b_taken { return; }
            }
            0x80139234 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x8013923C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013923C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0x00000063);
                let b_taken = p.r[2] == p.r[1];
                p.pc = if b_taken { 0x80139038 } else { 0x80139248 };
                if b_taken { return; }
            }
            0x80139248 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x80139250 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139250 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0x00000069);
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 106 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138BD4 } else { 0x8013925C };
                if b_taken { return; }
            }
            0x8013925C => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000068);
                p.pc = if b_taken { 0x80139274 } else { 0x80139264 };
                if b_taken { return; }
            }
            0x80139264 => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138B78 } else { 0x8013926C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013926c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013926C => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x80139274 };
                if b_taken { return; }
            }
            0x80139274 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0x0000006C);
                let b_taken = p.r[2] == p.r[1];
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138B98 } else { 0x80139280 };
                if b_taken { return; }
            }
            0x80139280 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x80139288 };
                if b_taken { return; }
            }
            0x80139288 => {
                p.cycles += 1;
                p.r[1] = 0u32.wrapping_add(0x00000075);
                p.pc = 0x8013928C;
            }
            0x8013928C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 118 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138C58 } else { 0x80139294 };
                if b_taken { return; }
            }
            0x80139294 => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000070);
                p.pc = if b_taken { 0x801392D0 } else { 0x8013929C };
            }
            0x8013929C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[1] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138EA8 } else { 0x801392A4 };
                if b_taken { return; }
            }
            0x801392A4 => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000006F);
                p.pc = if b_taken { 0x801392BC } else { 0x801392AC };
            }
            0x801392AC => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138D80 } else { 0x801392B4 };
                if b_taken { return; }
            }
            0x801392B4 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x801392BC };
                if b_taken { return; }
            }
            0x801392BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0x00000073);
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x8013905C } else { 0x801392C8 };
                if b_taken { return; }
            }
            0x801392C8 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x801392D0 };
                if b_taken { return; }
            }
            0x801392D0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0x00000078);
                let b_taken = p.r[2] == p.r[1];
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = if b_taken { 0x80138F00 } else { 0x801392DC };
                if b_taken { return; }
            }
            0x801392DC => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x801391AC } else { 0x801392E4 };
                if b_taken { return; }
            }
            0x801392E4 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.pc = 0x801392E8;
            }
            0x801392E8 => {
                p.cycles += 4;
                                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                let b_taken = p.r[1] == 0u32;
                p.pc = if b_taken { 0x8013932C } else { 0x801392F8 };
            }
            0x801392F8 => {
                p.cycles += 5;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & 0x1;
                let b_taken = p.r[25] != 0u32;
                p.pc = if b_taken { 0x8013932C } else { 0x8013930C };
            }
            0x8013930C => {
                p.cycles += 8;
                p.w8(p.r[9].wrapping_add(0x00000000), p.r[13] as u8);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[14] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.r[1] = if (p.r[6] as i32) < (p.r[14] as i32) { 1 } else { 0 };
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                let b_taken = p.r[1] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[14]);
                p.pc = if b_taken { 0x8013930C } else { 0x8013932C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013932C => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000278), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[10]);
                p.r[4] = p.r[9].wrapping_add(0u32);
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.r[31] = 0x80139348;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[12]);
                p.pc = 0x80139418;
                return;
            }
            0x80139348 => {
                p.cycles += 11;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[1] = if (p.r[6] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                p.r[11] = 0u32.wrapping_add(0x00000030);
                p.r[13] = 0u32.wrapping_add(0x00000020);
                p.r[31] = 0u32.wrapping_add(0xFFFFFFFE);
                let b_taken = p.r[1] == 0u32;
                p.r[10] = p.r[10].wrapping_add(p.r[6]);
                p.pc = if b_taken { 0x8013939C } else { 0x80139374 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139374(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139374 => {
                p.cycles += 3;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000280));
                                p.r[9] = p.r[25].wrapping_add(p.r[10]);
                p.pc = 0x80139380;
            }
            0x80139380 => {
                p.cycles += 7;
                p.w8(p.r[9].wrapping_add(0x00000000), p.r[13] as u8);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = if (p.r[6] as i32) < (p.r[15] as i32) { 1 } else { 0 };
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                let b_taken = p.r[1] != 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80139380 } else { 0x8013939C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013939C => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                let b_taken = p.r[2] != 0u32;
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = if b_taken { 0x80138938 } else { 0x801393AC };
                if b_taken { return; }
            }
            0x801393AC => {
                p.cycles += 10;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.pc = 0x801393D4;
            }
            0x801393D4 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.pc = 0x801393D8;
            }
            0x801393D8 => {
                p.cycles += 7;
                p.r[2] = p.r[10].wrapping_add(0u32);
                p.r[24] = p.r[14].wrapping_add(p.r[10]);
                p.w8(p.r[24].wrapping_add(0x00000000), 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[29] = p.r[29].wrapping_add(0x00000280);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801393F8 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000001B);
                p.pc = j_tgt;
                return;
            }
            0x80139408 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000002E);
                p.pc = j_tgt;
                return;
            }
            0x80139418 => {
                p.cycles += 3;
                p.r[1] = if p.r[4] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80139460 } else { 0x80139424 };
            }
            0x80139424 => {
                p.cycles += 3;
                p.r[2] = p.r[6].wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80139484 } else { 0x80139430 };
            }
            0x80139430 => {
                p.cycles += 2;
                p.r[3] = p.r[4].wrapping_add(p.r[6]);
                p.r[7] = p.r[5].wrapping_add(p.r[6]);
                p.pc = 0x80139438;
            }
            0x80139438 => {
                p.cycles += 7;
                p.r[14] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) > 0;
                p.w8(p.r[3].wrapping_add(0x00000001), p.r[14] as u8);
                p.pc = if b_taken { 0x80139438 } else { 0x80139454 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139454 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.pc = if b_taken { 0x80139484 } else { 0x8013945C };
            }
            0x8013945C => {
                p.cycles += 1;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80139460;
            }
            0x80139460 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80139484 } else { 0x80139468 };
            }
            0x80139468 => {
                p.cycles += 7;
                p.r[15] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) > 0;
                p.w8(p.r[4].wrapping_add(0xFFFFFFFF), p.r[15] as u8);
                p.pc = if b_taken { 0x80139468 } else { 0x80139484 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139484 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80139498 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x801394B4 } else { 0x801394AC };
            }
            0x801394AC => {
                p.cycles += 2;
                p.r[31] = 0x801394B4;
                p.pc = 0x801452F0;
                return;
            }
            0x801394B4 => {
                p.cycles += 2;
                p.r[31] = 0x801394BC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801396EC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801394bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801394BC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801394D0 => {
                p.cycles += 5;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x000049B0);
                p.r[3] = 0u32 | 0xF;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801394E4;
            }
            0x801394E4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801394E4 } else { 0x801394FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801394FC => {
                p.cycles += 5;
                p.r[6] = p.r[4].wrapping_add(0x00000040);
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x000049F0);
                p.r[3] = 0u32 | 0xF;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80139510;
            }
            0x80139510 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80139510 } else { 0x80139528 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139528 => {
                p.cycles += 5;
                p.r[6] = p.r[4].wrapping_add(0x00000080);
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x00004A34);
                p.r[3] = 0u32 | 0x1F;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013953C;
            }
            0x8013953C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013953C } else { 0x80139554 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139554 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8013955C => {
                p.cycles += 5;
                p.r[6] = 0x80160000;
                p.r[6] = p.r[6].wrapping_add(0x000049B0);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0u32 | 0xF;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80139570;
            }
            0x80139570 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80139570 } else { 0x80139588 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139588 => {
                p.cycles += 5;
                p.r[6] = 0x80160000;
                p.r[6] = p.r[6].wrapping_add(0x000049F0);
                p.r[5] = p.r[4].wrapping_add(0x00000040);
                p.r[3] = 0u32 | 0xF;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013959C;
            }
            0x8013959C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[3] != p.r[7];
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013959C } else { 0x801395B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801395B4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801395BC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801395C8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[5] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801395EC } else { 0x801395D8 };
            }
            0x801395D8 => {
                p.cycles += 5;
                p.r[3] = 0xF7FF0000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.pc = 0x801395F8;
            }
            0x801395EC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] | p.r[3];
                p.pc = 0x801395F8;
            }
            0x801395F8 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[5] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x02000000;
                p.pc = if b_taken { 0x80139614 } else { 0x80139608 };
            }
            0x80139608 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2] | p.r[3];
                p.pc = 0x80139624;
                return;
            }
            0x80139614 => {
                p.cycles += 4;
                p.r[3] = 0xFDFF0000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.pc = 0x80139624;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139624(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139624 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[31] = 0x80139634;
                p.pc = 0x801397F4;
                return;
            }
            0x80139634 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139644 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139654;
                p.pc = 0x80139888;
                return;
            }
            0x80139654 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139664 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139674;
                p.pc = 0x80139918;
                return;
            }
            0x80139674 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139684 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139694;
                p.pc = 0x801399B0;
                return;
            }
            0x80139694 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801396A4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x801396B8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145350;
                return;
            }
            0x801396B8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801396C8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x801396DC;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80145350;
                return;
            }
            0x801396DC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801396EC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80139710 } else { 0x801396FC };
            }
            0x801396FC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x80000000;
                p.pc = if b_taken { 0x80139774 } else { 0x80139708 };
            }
            0x80139708 => {
                p.cycles += 2;
                p.pc = 0x801397CC;
            }
            0x80139710 => {
                p.cycles += 19;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                p.r[2] = 0x80000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004ABC));
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x000049AC);
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                p.r[5] = 0u32 | 0x20;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                p.r[2] = 0x60000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x8013975C;
                p.pc = 0x801397F4;
                return;
            }
            0x8013975C => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x00004A30);
                p.r[31] = 0x8013976C;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x801397F4;
                return;
            }
            0x8013976C => {
                p.cycles += 2;
                p.pc = 0x801397E4;
                return;
            }
            0x80139774 => {
                p.cycles += 22;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004ABC));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = 0x60000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x801397E4;
                return;
            }
            0x801397CC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000003D0);
                p.r[31] = 0x801397DC;
                p.pc = 0x801388A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801397dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801397DC => {
                p.cycles += 2;
                p.r[31] = 0x801397E4;
                p.pc = 0x80138848;
                return;
            }
            0x801397E4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801397F4 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80139810;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80139918;
                return;
            }
            0x80139810 => {
                p.cycles += 30;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AEC));
                p.r[16] = p.r[16] >> 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[16] = p.r[16] << 16;
                p.r[2] = p.r[2] | 0x88;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AB4));
                p.r[2] = p.r[17].wrapping_add(0x00000004);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AB8));
                p.r[16] = p.r[16] | 0x20;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[16]);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE4));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[4] = 0x01000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004ABC));
                p.r[4] = p.r[4] | 0x201;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139888 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x801398A4;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801399B0;
                return;
            }
            0x801398A4 => {
                p.cycles += 29;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AEC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[16] = p.r[16] >> 5;
                p.r[2] = p.r[2] | 0x88;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                p.r[16] = p.r[16] << 16;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC0));
                p.r[16] = p.r[16] | 0x20;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[17]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC4));
                p.r[3] = 0x01000000;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[16]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                p.r[3] = p.r[3] | 0x200;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139918 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                p.r[2] = 0x00100000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = 0x20000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801399A0 } else { 0x80139944 };
            }
            0x80139944 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80139948;
            }
            0x80139948 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80139980 } else { 0x80139968 };
            }
            0x80139968 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000003EC);
                p.r[31] = 0x80139978;
                p.pc = 0x80139A48;
                return;
            }
            0x80139978 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801399A0;
            }
            0x80139980 => {
                p.cycles += 8;
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AE8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80139948 } else { 0x801399A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801399A0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801399B0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AC8));
                p.r[2] = 0x00100000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80139A38 } else { 0x801399DC };
            }
            0x801399DC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801399E0;
            }
            0x801399E0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80139A18 } else { 0x80139A00 };
            }
            0x80139A00 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000003FC);
                p.r[31] = 0x80139A10;
                p.pc = 0x80139A48;
                return;
            }
            0x80139A10 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80139A38;
            }
            0x80139A18 => {
                p.cycles += 8;
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801399E0 } else { 0x80139A38 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139A38 => {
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

pub fn f_80139a48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139A48 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x0000046C);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80139A64;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x801388A8;
                return;
            }
            0x80139A64 => {
                p.cycles += 23;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x0000040C);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AE8));
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004ABC));
                p.r[16] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AB4));
                p.r[5] = p.r[5] >> 24;
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC0));
                p.r[5] = p.r[5] & 0x1;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[6] = p.r[6] >> 24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[7] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x80139AC0;
                p.r[6] = p.r[6] & 0x1;
                p.pc = 0x801388A8;
                return;
            }
            0x80139AC0 => {
                p.cycles += 21;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000434);
                p.r[5] = !(0u32 | p.r[16]);
                p.r[5] = p.r[5] >> 31;
                p.r[6] = p.r[16] >> 30;
                p.r[6] = p.r[6] & 0x1;
                p.r[7] = p.r[16] >> 29;
                p.r[7] = p.r[7] & 0x1;
                p.r[2] = p.r[16] >> 28;
                p.r[2] = p.r[2] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[16] >> 27;
                p.r[2] = p.r[2] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[16] >> 25;
                p.r[2] = p.r[2] & 0x1;
                p.r[16] = p.r[16] >> 23;
                p.r[16] = p.r[16] & 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x80139B14;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[16]);
                p.pc = 0x801388A8;
                return;
            }
            0x80139B14 => {
                p.cycles += 26;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AE8));
                p.r[2] = 0x80000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004ABC));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AC8));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AC8));
                p.r[4] = 0x80160000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004AE8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[3] = 0x60000000;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139B7C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80139B8C;
                p.pc = 0x80139BEC;
                return;
            }
            0x80139B8C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139B9C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80139BB8;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80139C1C;
                return;
            }
            0x80139BB8 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80139BD4 } else { 0x80139BC8 };
            }
            0x80139BC8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80139BD4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80139F50;
                return;
            }
            0x80139BD4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139BEC => {
                p.cycles += 4;
                p.r[3] = 0x80160000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004AF0));
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80139C04 } else { 0x80139BFC };
            }
            0x80139BFC => {
                p.cycles += 2;
                p.r[2] = p.r[4] << 1;
                p.pc = 0x80139C0C;
            }
            0x80139C04 => {
                p.cycles += 2;
                p.r[2] = 0x00FF0000;
                p.r[2] = p.r[2] | 0xFFFF;
                p.pc = 0x80139C0C;
            }
            0x80139C0C => {
                p.cycles += 4;
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004AF0), p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80139C1C => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80139C60 } else { 0x80139C24 };
            }
            0x80139C24 => {
                p.cycles += 15;
                p.r[5] = 0x80160000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004AF4));
                p.r[10] = 0x80160000;
                p.r[10] = p.r32(p.r[10].wrapping_add(0x00004AF8));
                p.r[8] = 0x80160000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0x00004AFC));
                p.r[4] = 0x80160000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004B00));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AF0));
                p.r[6] = 0x80160000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004B04));
                p.r[2] = p.r[2] << 1;
                p.r[11] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80139CF8;
                return;
            }
            0x80139C60 => {
                p.cycles += 18;
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004AF0));
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << 1;
                p.r[11] = p.r[5].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[10] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80139CB4 } else { 0x80139CA8 };
            }
            0x80139CA8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80139F48 } else { 0x80139CB4 };
                if b_taken { return; }
            }
            0x80139CB4 => {
                p.cycles += 12;
                p.r[8] = p.r[4].wrapping_add(0x00000004);
                p.r[6] = 0u32 | 0xA;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[7] = p.r[10] << 10;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[4] = p.r[2] | p.r[3];
                p.r[3] = p.r[4] >> 22;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[4] = p.r[4] << 10;
                p.pc = if b_taken { 0x80139CEC } else { 0x80139CE4 };
                if b_taken { return; }
            }
            0x80139CE4 => {
                p.cycles += 2;
                p.r[2] = p.r[7] | p.r[3];
                p.pc = 0x80139CF4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139cec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139CEC => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.r[2] = p.r[7] | p.r[2];
                p.pc = 0x80139CF4;
            }
            0x80139CF4 => {
                p.cycles += 1;
                p.w16(p.r[9].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x80139CF8;
            }
            0x80139CF8 => {
                p.cycles += 1;
                p.r[2] = p.r[4] >> 19;
                p.pc = 0x80139CFC;
            }
            0x80139CFC => {
                p.cycles += 8;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] >> 15;
                p.pc = if b_taken { 0x80139D50 } else { 0x80139D1C };
            }
            0x80139D1C => {
                p.cycles += 8;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(0x00000008);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 8;
                p.pc = if b_taken { 0x80139D50 } else { 0x80139D3C };
            }
            0x80139D3C => {
                p.cycles += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x80139D50;
            }
            0x80139D50 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << (p.r[2] & 31);
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80139D80 } else { 0x80139D6C };
            }
            0x80139D6C => {
                p.cycles += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x80139D80;
            }
            0x80139D80 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xFE00;
                p.pc = if b_taken { 0x80139E74 } else { 0x80139D9C };
                if b_taken { return; }
            }
            0x80139D9C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = p.r[4] >> 22;
                p.pc = if b_taken { 0x80139DEC } else { 0x80139DA4 };
            }
            0x80139DA4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80139F00 } else { 0x80139DB0 };
                if b_taken { return; }
            }
            0x80139DB0 => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x0000000A);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 10;
                p.pc = if b_taken { 0x80139DD4 } else { 0x80139DC0 };
            }
            0x80139DC0 => {
                p.cycles += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x80139DD4;
            }
            0x80139DD4 => {
                p.cycles += 4;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[7] = p.r[10] << 10;
                p.pc = if b_taken { 0x80139ED8 } else { 0x80139DE4 };
                if b_taken { return; }
            }
            0x80139DE4 => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.pc = 0x80139EE4;
                return;
            }
            0x80139DEC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                p.pc = if b_taken { 0x80139E74 } else { 0x80139E08 };
                if b_taken { return; }
            }
            0x80139E08 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80139E20 } else { 0x80139E10 };
            }
            0x80139E10 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] >> 19;
                p.pc = if b_taken { 0x80139CFC } else { 0x80139E18 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139E18 => {
                p.cycles += 2;
                p.pc = 0x80139E2C;
                return;
            }
            0x80139E20 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFE00;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[4] >> 22;
                p.pc = if b_taken { 0x80139DA4 } else { 0x80139E2C };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139e2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139E2C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                p.pc = if b_taken { 0x80139E74 } else { 0x80139E48 };
            }
            0x80139E48 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80139E60 } else { 0x80139E50 };
            }
            0x80139E50 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[4] >> 19;
                p.pc = if b_taken { 0x80139CFC } else { 0x80139E58 };
                if b_taken { return; }
            }
            0x80139E58 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = 0x80139CFC;
                return;
            }
            0x80139E60 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFE00;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[4] >> 22;
                p.pc = if b_taken { 0x80139E98 } else { 0x80139E6C };
            }
            0x80139E6C => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = 0x80139CF8;
                return;
            }
            0x80139E74 => {
                p.cycles += 9;
                p.r[2] = p.r[4] >> 16;
                p.r[4] = p.r[4] << 16;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x80139CF8;
                return;
            }
            0x80139E98 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80139F00 } else { 0x80139EA4 };
            }
            0x80139EA4 => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x0000000A);
                p.r[2] = p.r[6] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] << 10;
                p.pc = if b_taken { 0x80139EC8 } else { 0x80139EB4 };
            }
            0x80139EB4 => {
                p.cycles += 5;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x80139EC8;
            }
            0x80139EC8 => {
                p.cycles += 4;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[7] = p.r[10] << 10;
                p.pc = if b_taken { 0x80139EE0 } else { 0x80139ED8 };
            }
            0x80139ED8 => {
                p.cycles += 2;
                p.r[2] = p.r[7] | p.r[3];
                p.pc = 0x80139EE8;
            }
            0x80139EE0 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.pc = 0x80139EE4;
            }
            0x80139EE4 => {
                p.cycles += 1;
                p.r[2] = p.r[7] | p.r[2];
                p.pc = 0x80139EE8;
            }
            0x80139EE8 => {
                p.cycles += 4;
                p.w16(p.r[9].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if p.r[11] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80139F20 } else { 0x80139EF8 };
            }
            0x80139EF8 => {
                p.cycles += 2;
                p.r[2] = p.r[4] >> 19;
                p.pc = 0x80139CFC;
                return;
            }
            0x80139F00 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xFE00;
                p.r[3] = 0u32 | 0x3F;
                p.pc = 0x80139F08;
            }
            0x80139F08 => {
                p.cycles += 4;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80139F08 } else { 0x80139F18 };
                if p.cycles >= p.next_event { return; }
            }
            0x80139F18 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80139F48;
                return;
            }
            0x80139F20 => {
                p.cycles += 10;
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004AF4), p.r[5]);
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004AF8), p.r[10]);
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004AFC), p.r[8]);
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004B00), p.r[4]);
                p.r[1] = 0x80160000;
                p.w32(p.r[1].wrapping_add(0x00004B04), p.r[6]);
                p.pc = 0x80139F48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80139f48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80139F48 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80139F50 => {
                p.cycles += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[1] = 0x801F0000;
                p.w32(p.r[1].wrapping_add(0x00005A8C), 0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005AE0), 0u32);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFACF0), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00001CBC), 0u32);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[17] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80139FD4 } else { 0x80139FBC };
            }
            0x80139FBC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x0000047C);
                p.r[31] = 0x80139FCC;
                p.pc = 0x801388A8;
                return;
            }
            0x80139FCC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013A314;
                return;
            }
            0x80139FD4 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), 0u32);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[4].wrapping_add(0x00000004);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB80C), p.r[3]);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[2]);
                p.r[31] = 0x8013A008;
                p.pc = 0x8013A32C;
                return;
            }
            0x8013A008 => {
                p.cycles += 5;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[4] = p.r[17] << 10;
                p.pc = if b_taken { 0x8013A024 } else { 0x8013A01C };
            }
            0x8013A01C => {
                p.cycles += 2;
                p.r[2] = p.r[4] | p.r[3];
                p.pc = 0x8013A02C;
            }
            0x8013A024 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.pc = 0x8013A028;
            }
            0x8013A028 => {
                p.cycles += 1;
                p.r[2] = p.r[4] | p.r[2];
                p.pc = 0x8013A02C;
            }
            0x8013A02C => {
                p.cycles += 1;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x8013A030;
            }
            0x8013A030 => {
                p.cycles += 11;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00002B18));
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.r[2] = p.r[5] >> 19;
                p.r[2] = p.r[2] << 3;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 15;
                p.pc = if b_taken { 0x8013A0C4 } else { 0x8013A05C };
            }
            0x8013A05C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002D18));
                p.r[5] = p.r[5] << (p.r[2] & 31);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[5]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A1AC } else { 0x8013A090 };
            }
            0x8013A090 => {
                p.cycles += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB80C));
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB80C), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[4] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[5];
                p.pc = 0x8013A1A4;
            }
            0x8013A0C4 => {
                p.cycles += 15;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002D18));
                p.r[5] = p.r[5] << 8;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[5]);
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A138 } else { 0x8013A100 };
            }
            0x8013A100 => {
                p.cycles += 14;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB80C));
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB80C), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[4] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[5];
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[2]);
                p.pc = 0x8013A138;
            }
            0x8013A138 => {
                p.cycles += 15;
                p.r[4] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B18));
                p.r[5] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002D18));
                p.r[4] = p.r[2] << (p.r[4] & 31);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[5] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[5]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A1AC } else { 0x8013A174 };
            }
            0x8013A174 => {
                p.cycles += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB80C));
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB80C), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[5] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[4];
                p.pc = 0x8013A1A4;
            }
            0x8013A1A4 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[2]);
                p.pc = 0x8013A1AC;
            }
            0x8013A1AC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xFE00;
                p.pc = if b_taken { 0x8013A298 } else { 0x8013A1C8 };
                if b_taken { return; }
            }
            0x8013A1C8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8013A210 } else { 0x8013A1D0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a1d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A1D0 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B18));
                                p.r[3] = p.r[2] >> 22;
                p.r[2] = 0u32 | 0x3FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x8013A2F8 } else { 0x8013A1EC };
            }
            0x8013A1EC => {
                p.cycles += 2;
                p.r[31] = 0x8013A1F4;
                p.pc = 0x8013A32C;
                return;
            }
            0x8013A1F4 => {
                p.cycles += 5;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[17] << 10;
                p.pc = if b_taken { 0x8013A01C } else { 0x8013A208 };
                if b_taken { return; }
            }
            0x8013A208 => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                p.pc = 0x8013A028;
                return;
            }
            0x8013A210 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013A298 } else { 0x8013A22C };
            }
            0x8013A22C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A244 } else { 0x8013A234 };
            }
            0x8013A234 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013A030 } else { 0x8013A23C };
                if b_taken { return; }
            }
            0x8013A23C => {
                p.cycles += 2;
                p.pc = 0x8013A250;
            }
            0x8013A244 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFE00;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8013A1D0 } else { 0x8013A250 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013A250 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013A298 } else { 0x8013A26C };
            }
            0x8013A26C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A284 } else { 0x8013A274 };
            }
            0x8013A274 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013A030 } else { 0x8013A27C };
                if b_taken { return; }
            }
            0x8013A27C => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.pc = 0x8013A030;
                return;
            }
            0x8013A284 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFE00;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8013A1D0 } else { 0x8013A290 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013A290 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.pc = 0x8013A030;
                return;
            }
            0x8013A298 => {
                p.cycles += 24;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002B1A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B18));
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB80C));
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.r[4].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[3]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB80C), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002D18));
                                p.r[2] = p.r[2] << (p.r[4] & 31);
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[2]);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.pc = 0x8013A030;
                return;
            }
            0x8013A2F8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xFE00;
                p.r[3] = 0u32 | 0x3F;
                p.pc = 0x8013A300;
            }
            0x8013A300 => {
                p.cycles += 4;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x8013A300 } else { 0x8013A310 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013A310 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A314;
            }
            0x8013A314 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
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

