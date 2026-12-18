// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F7364 {
        if v_pc >= 0x800F6480 && v_pc <= 0x800F65BC { f_800f6480(p); return; }
        if v_pc >= 0x800F65C4 && v_pc <= 0x800F6834 { f_800f65c4(p); return; }
        if v_pc >= 0x800F6860 && v_pc <= 0x800F6A28 { f_800f6860(p); return; }
        if v_pc >= 0x800F6A34 && v_pc <= 0x800F6C54 { f_800f6a34(p); return; }
        if v_pc >= 0x800F6C58 && v_pc <= 0x800F6EA8 { f_800f6c58(p); return; }
        if v_pc >= 0x800F6EBC && v_pc <= 0x800F6FC0 { f_800f6ebc(p); return; }
        if v_pc >= 0x800F6FD0 && v_pc <= 0x800F71D4 { f_800f6fd0(p); return; }
        if v_pc >= 0x800F71D8 && v_pc <= 0x800F7360 { f_800f71d8(p); return; }
    } else {
        if v_pc >= 0x800F7364 && v_pc <= 0x800F75EC { f_800f7364(p); return; }
        if v_pc >= 0x800F761C && v_pc <= 0x800F781C { f_800f761c(p); return; }
        if v_pc >= 0x800F78DC && v_pc <= 0x800F7B7C { f_800f78dc(p); return; }
        if v_pc >= 0x800F7B80 && v_pc <= 0x800F7D54 { f_800f7b80(p); return; }
        if v_pc >= 0x800F7D9C && v_pc <= 0x800F7F98 { f_800f7d9c(p); return; }
        if v_pc >= 0x800F7FB0 && v_pc <= 0x800F811C { f_800f7fb0(p); return; }
        if v_pc >= 0x800F8124 && v_pc <= 0x800F82F8 { f_800f8124(p); return; }
        if v_pc >= 0x800F8330 && v_pc <= 0x800F8500 { f_800f8330(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f6480(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6480 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800F649C } else { 0x800F6490 };
            }
            0x800F6490 => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F644C } else { 0x800F649C };
                if b_taken { return; }
            }
            0x800F649C => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F64FC } else { 0x800F64A4 };
            }
            0x800F64A4 => {
                p.cycles += 2;
                p.r[31] = 0x800F64AC;
                p.pc = 0x80138888;
                return;
            }
            0x800F64AC => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x800F64BC } else { 0x800F64B8 };
            }
            0x800F64B8 => {
                p.cycles += 1;
                p.on_break(0x800F64B8);
                return;
            }
            0x800F64BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F64D4 } else { 0x800F64C8 };
            }
            0x800F64C8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F64D4 } else { 0x800F64D0 };
            }
            0x800F64D0 => {
                p.cycles += 1;
                p.on_break(0x800F64D0);
                return;
            }
            0x800F64D4 => {
                p.cycles += 10;
                p.r[5] = p.hi;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002B28);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F64FC;
            }
            0x800F64FC => {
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
            0x800F6518 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F65C4 } else { 0x800F655C };
                if b_taken { return; }
            }
            0x800F655C => {
                p.cycles += 2;
                p.r[31] = 0x800F6564;
                p.pc = 0x80138888;
                return;
            }
            0x800F6564 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F6598 } else { 0x800F6594 };
            }
            0x800F6594 => {
                p.cycles += 1;
                p.on_break(0x800F6594);
                return;
            }
            0x800F6598 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F65B0 } else { 0x800F65A4 };
            }
            0x800F65A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F65B0 } else { 0x800F65AC };
            }
            0x800F65AC => {
                p.cycles += 1;
                p.on_break(0x800F65AC);
                return;
            }
            0x800F65B0 => {
                p.cycles += 3;
                p.r[16] = p.hi;
                p.pc = 0x800F65C4;
                return;
            }
            0x800F65BC => {
                p.cycles += 2;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F66E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f65c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F65C4 => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[18] = 0x801B0000;
                p.r[18] = p.r[18].wrapping_add(0x00001DF2);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F65FC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F763C;
                return;
            }
            0x800F65FC => {
                p.cycles += 2;
                p.r[31] = 0x800F6604;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800F6604 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800F6610;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800F6610 => {
                p.cycles += 2;
                p.r[31] = 0x800F6618;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F68D8;
                return;
            }
            0x800F6618 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[31] = 0x800F6624;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F763C;
                return;
            }
            0x800F6624 => {
                p.cycles += 2;
                p.r[31] = 0x800F662C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800F662C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800F6638;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800F6638 => {
                p.cycles += 2;
                p.r[31] = 0x800F6640;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F68D8;
                return;
            }
            0x800F6640 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F66E0 } else { 0x800F666C };
            }
            0x800F666C => {
                p.cycles += 1;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800F6670;
            }
            0x800F6670 => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000053C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800F65BC } else { 0x800F66B0 };
                if b_taken { return; }
            }
            0x800F66B0 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6670 } else { 0x800F66E0 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F66E0 => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[18] = 0x801B0000;
                p.r[18] = p.r[18].wrapping_add(0x00001DF2);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000053C)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F6724;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F763C;
                return;
            }
            0x800F6724 => {
                p.cycles += 2;
                p.r[31] = 0x800F672C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800F672C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800F6738;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800F6738 => {
                p.cycles += 2;
                p.r[31] = 0x800F6740;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F68D8;
                return;
            }
            0x800F6740 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6774 } else { 0x800F6770 };
            }
            0x800F6770 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6774;
            }
            0x800F6774 => {
                p.cycles += 48;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.pc = 0x800F6834;
            }
            0x800F6834 => {
                p.cycles += 11;
                p.w16(p.r[17].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x0000006D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000488)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x000005E4);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[31] = 0x800F6860;
                p.pc = 0x800F34D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6860(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6860 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[31] = 0x800F6888;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F3628;
                return;
            }
            0x800F6888 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[31] = 0x800F68B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F3670;
                return;
            }
            0x800F68B0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800F68BC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F0944;
                return;
            }
            0x800F68BC => {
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
            0x800F68D8 => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000462), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000464), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000488), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004D4));
                                p.w32(p.r[16].wrapping_add(0x000004D0), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000047A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000071)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6A44 } else { 0x800F6934 };
                if b_taken { return; }
            }
            0x800F6934 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F696C } else { 0x800F694C };
            }
            0x800F694C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6958;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F6958 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.pc = if b_taken { 0x800F6964 } else { 0x800F6960 };
            }
            0x800F6960 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800F6964;
            }
            0x800F6964 => {
                p.cycles += 2;
                p.r[5] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800F6A3C;
                return;
            }
            0x800F696C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F69B0 } else { 0x800F6984 };
            }
            0x800F6984 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6990;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F6990 => {
                p.cycles += 8;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[5] = p.r[6].wrapping_sub(p.r[2]);
                p.pc = 0x800F6A3C;
                return;
            }
            0x800F69B0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F69E0 } else { 0x800F69C0 };
            }
            0x800F69C0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F69CC;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F69CC => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[5] = p.r[2] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x800F6A3C;
                return;
            }
            0x800F69E0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F6A28 } else { 0x800F69F8 };
            }
            0x800F69F8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6A04;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F6A04 => {
                p.cycles += 9;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[5] = p.r[6].wrapping_sub(p.r[2]);
                p.pc = 0x800F6A3C;
                return;
            }
            0x800F6A28 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6A34;
                p.pc = 0x800FE4F0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6a34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6A34 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F6A3C;
            }
            0x800F6A3C => {
                p.cycles += 2;
                p.r[31] = 0x800F6A44;
                p.pc = 0x800FE478;
                return;
            }
            0x800F6A44 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800F6A68 } else { 0x800F6A58 };
            }
            0x800F6A58 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000451), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), 0u32 as u8);
                p.pc = 0x800F6ACC;
            }
            0x800F6A68 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800F6A9C } else { 0x800F6A78 };
            }
            0x800F6A78 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x48;
                p.pc = if b_taken { 0x800F6A9C } else { 0x800F6A90 };
            }
            0x800F6A90 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000478), p.r[2] as u16);
                p.pc = 0x800F6AA0;
            }
            0x800F6A9C => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000478), 0u32 as u16);
                p.pc = 0x800F6AA0;
            }
            0x800F6AA0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F6AC4 } else { 0x800F6AB4 };
            }
            0x800F6AB4 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000451), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), 0u32 as u8);
                p.pc = 0x800F6ACC;
            }
            0x800F6AC4 => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000451), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), p.r[2] as u8);
                p.pc = 0x800F6ACC;
            }
            0x800F6ACC => {
                p.cycles += 33;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E4));
                                p.w32(p.r[16].wrapping_add(0x000004DC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E8));
                                p.w32(p.r[16].wrapping_add(0x000004E0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004EC));
                                p.w32(p.r[16].wrapping_add(0x000004E4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004F0));
                                p.w32(p.r[16].wrapping_add(0x000004E8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F6B5C } else { 0x800F6B50 };
            }
            0x800F6B50 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000454), 0u32 as u8);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6B64;
            }
            0x800F6B5C => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000454), p.r[2] as u8);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6B64;
            }
            0x800F6B64 => {
                p.cycles += 2;
                p.r[31] = 0x800F6B6C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800F6B6C => {
                p.cycles += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x000004D8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000049C), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A0), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000049C));
                p.pc = 0x800F6C2C;
            }
            0x800F6C2C => {
                p.cycles += 3;
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F6C3C } else { 0x800F6C38 };
            }
            0x800F6C38 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F6C3C;
            }
            0x800F6C3C => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044B), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A0));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F6C58 } else { 0x800F6C54 };
                if b_taken { return; }
            }
            0x800F6C54 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F6C58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6c58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6C58 => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F6C80 } else { 0x800F6C70 };
            }
            0x800F6C70 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044C)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F6C80;
            }
            0x800F6C80 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x0000044A), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F6D14 } else { 0x800F6C94 };
            }
            0x800F6C94 => {
                p.cycles += 32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000049C));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004B4), p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004B8), p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6D90;
            }
            0x800F6D14 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F6D5C } else { 0x800F6D24 };
            }
            0x800F6D24 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004B4), p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6D90;
            }
            0x800F6D5C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004B8), p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6D90;
            }
            0x800F6D90 => {
                p.cycles += 2;
                p.r[31] = 0x800F6D98;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EB5F4;
                return;
            }
            0x800F6D98 => {
                p.cycles += 10;
                p.w8(p.r[16].wrapping_add(0x00000448), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000047E), 0u32 as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800F6DC8 } else { 0x800F6DC0 };
            }
            0x800F6DC0 => {
                p.cycles += 2;
                p.r[31] = 0x800F6DC8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6DDC;
                return;
            }
            0x800F6DC8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F6DDC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x0000045C), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045D), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F6E58 } else { 0x800F6E10 };
            }
            0x800F6E10 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x28;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F6E58 } else { 0x800F6E28 };
            }
            0x800F6E28 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0xB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F6E58 } else { 0x800F6E40 };
            }
            0x800F6E40 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x2C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F6F54 } else { 0x800F6E58 };
                if b_taken { return; }
            }
            0x800F6E58 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F6ED4 } else { 0x800F6E6C };
                if b_taken { return; }
            }
            0x800F6E6C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800F6ED8 } else { 0x800F6E80 };
                if b_taken { return; }
            }
            0x800F6E80 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6EA8 } else { 0x800F6E94 };
            }
            0x800F6E94 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6ED0 } else { 0x800F6EA8 };
                if b_taken { return; }
            }
            0x800F6EA8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800F6ED8 } else { 0x800F6EBC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6ebc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6EBC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800F6ED8 } else { 0x800F6ED0 };
            }
            0x800F6ED0 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F6ED4;
            }
            0x800F6ED4 => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800F6ED8;
            }
            0x800F6ED8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F6F54 } else { 0x800F6EE0 };
            }
            0x800F6EE0 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F6EF4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800F6EF4 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F6F10 } else { 0x800F6F04 };
            }
            0x800F6F04 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800F6F1C;
            }
            0x800F6F10 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800F6F1C;
            }
            0x800F6F1C => {
                p.cycles += 3;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800F6F28;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011ED4C;
                return;
            }
            0x800F6F28 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F6F40 } else { 0x800F6F34 };
            }
            0x800F6F34 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F6F40 } else { 0x800F6F3C };
            }
            0x800F6F3C => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000045D), p.r[2] as u8);
                p.pc = 0x800F6F40;
            }
            0x800F6F40 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F6F54 } else { 0x800F6F50 };
            }
            0x800F6F50 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000045C), p.r[2] as u8);
                p.pc = 0x800F6F54;
            }
            0x800F6F54 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F6F6C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x800F730C } else { 0x800F6F84 };
                if b_taken { return; }
            }
            0x800F6F84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7004 } else { 0x800F6F94 };
                if b_taken { return; }
            }
            0x800F6F94 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800F6FD0 } else { 0x800F6FA8 };
                if b_taken { return; }
            }
            0x800F6FA8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6FC0;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F6FC0 => {
                p.cycles += 4;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.pc = 0x800F7128;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6fd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6FD0 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6FF0;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F6FF0 => {
                p.cycles += 5;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.pc = 0x800F7128;
            }
            0x800F7004 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F7020 } else { 0x800F701C };
            }
            0x800F701C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F7020;
            }
            0x800F7020 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 455 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7060 } else { 0x800F702C };
            }
            0x800F702C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.pc = 0x800F7238;
                return;
            }
            0x800F7060 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F707C } else { 0x800F7078 };
            }
            0x800F7078 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F707C;
            }
            0x800F707C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1285 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F71E8 } else { 0x800F7088 };
                if b_taken { return; }
            }
            0x800F7088 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F7094;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F7094 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F70E0 } else { 0x800F70AC };
            }
            0x800F70AC => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800F71CC;
            }
            0x800F70E0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F7140 } else { 0x800F70F0 };
            }
            0x800F70F0 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = p.r[4] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.pc = 0x800F7128;
            }
            0x800F7128 => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.pc = 0x800F7238;
                return;
            }
            0x800F7140 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F71A8 } else { 0x800F7158 };
            }
            0x800F7158 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[3] as u16);
                p.pc = 0x800F7238;
                return;
            }
            0x800F71A8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800F71CC;
            }
            0x800F71CC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F71D8 } else { 0x800F71D4 };
                if b_taken { return; }
            }
            0x800F71D4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800F71D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f71d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F71D8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.pc = 0x800F7238;
            }
            0x800F71E8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F71F4;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800F71F4 => {
                p.cycles += 17;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.pc = 0x800F7238;
            }
            0x800F7238 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800F7258 } else { 0x800F7254 };
            }
            0x800F7254 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.pc = 0x800F7258;
            }
            0x800F7258 => {
                p.cycles += 2;
                p.r[31] = 0x800F7260;
                p.pc = 0x8011D94C;
                return;
            }
            0x800F7260 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x78;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 121 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F732C } else { 0x800F7270 };
            }
            0x800F7270 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x800F7288 } else { 0x800F7278 };
            }
            0x800F7278 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800F729C } else { 0x800F7280 };
            }
            0x800F7280 => {
                p.cycles += 2;
                p.pc = 0x800F732C;
            }
            0x800F7288 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8C;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800F72CC } else { 0x800F7294 };
            }
            0x800F7294 => {
                p.cycles += 2;
                p.pc = 0x800F732C;
            }
            0x800F729C => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.pc = 0x800F732C;
            }
            0x800F72CC => {
                p.cycles += 16;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.pc = 0x800F732C;
            }
            0x800F730C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.pc = 0x800F732C;
            }
            0x800F732C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000572)) as u32;
                p.r[3] = 0u32 | 0x7D0;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F734C } else { 0x800F7348 };
            }
            0x800F7348 => {
                p.cycles += 1;
                p.on_break(0x800F7348);
                return;
            }
            0x800F734C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F7364 } else { 0x800F7358 };
                if b_taken { return; }
            }
            0x800F7358 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F7364 } else { 0x800F7360 };
                if b_taken { return; }
            }
            0x800F7360 => {
                p.cycles += 1;
                p.on_break(0x800F7360);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7364(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F7364 => {
                p.cycles += 8;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7388 } else { 0x800F7384 };
            }
            0x800F7384 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[3] as u16);
                p.pc = 0x800F7388;
            }
            0x800F7388 => {
                p.cycles += 2;
                p.r[31] = 0x800F7390;
                p.pc = 0x8015531C;
                return;
            }
            0x800F7390 => {
                p.cycles += 48;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[5] = 0x51EB0000;
                p.r[5] = p.r[5] | 0x851F;
                p.op_mult(p.r[4], p.r[5]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000572)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000005C0), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.pc = 0x800F7450;
            }
            0x800F7450 => {
                p.cycles += 30;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A4), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A8), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A4));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F74CC } else { 0x800F74C8 };
            }
            0x800F74C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F74CC;
            }
            0x800F74CC => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044E), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A8));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F74E8 } else { 0x800F74E4 };
            }
            0x800F74E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F74E8;
            }
            0x800F74E8 => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F7510 } else { 0x800F7500 };
            }
            0x800F7500 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044F)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F7510;
            }
            0x800F7510 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x0000044D), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F75A4 } else { 0x800F7524 };
            }
            0x800F7524 => {
                p.cycles += 32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004BC), p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A8));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004C0), p.r[3]);
                p.pc = 0x800F761C;
                return;
            }
            0x800F75A4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F75EC } else { 0x800F75B4 };
            }
            0x800F75B4 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004BC), p.r[2]);
                p.pc = 0x800F761C;
                return;
            }
            0x800F75EC => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004C0), p.r[2]);
                p.pc = 0x800F761C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f761c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F761C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F763C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                let b_taken = p.r[5] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.pc = if b_taken { 0x800F7668 } else { 0x800F7658 };
            }
            0x800F7658 => {
                p.cycles += 4;
                p.w16(p.r[16].wrapping_add(0x00000466), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000047C), 0u32 as u16);
                p.pc = 0x800F781C;
            }
            0x800F7668 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F77E0 } else { 0x800F7680 };
            }
            0x800F7680 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F7768 } else { 0x800F76B8 };
            }
            0x800F76B8 => {
                p.cycles += 2;
                p.r[17] = 0x801B0000;
                p.r[17] = p.r[17].wrapping_add(0x00001DF2);
                p.pc = 0x800F76C0;
            }
            0x800F76C0 => {
                p.cycles += 2;
                p.r[31] = 0x800F76C8;
                p.pc = 0x80138888;
                return;
            }
            0x800F76C8 => {
                p.cycles += 14;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F7704 } else { 0x800F7700 };
            }
            0x800F7700 => {
                p.cycles += 1;
                p.on_break(0x800F7700);
                return;
            }
            0x800F7704 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F771C } else { 0x800F7710 };
            }
            0x800F7710 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F771C } else { 0x800F7718 };
            }
            0x800F7718 => {
                p.cycles += 1;
                p.on_break(0x800F7718);
                return;
            }
            0x800F771C => {
                p.cycles += 19;
                p.r[5] = p.hi;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800F76C0 } else { 0x800F7768 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F7768 => {
                p.cycles += 30;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0x00001DF2);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w16(p.r[16].wrapping_add(0x0000047C), p.r[2] as u16);
                p.pc = 0x800F781C;
            }
            0x800F77E0 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x00001DE8);
                p.r[31] = 0x800F7810;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800F7B00;
                return;
            }
            0x800F7810 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000047C), p.r[3] as u16);
                p.pc = 0x800F781C;
            }
            0x800F781C => {
                p.cycles += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.op_mult(p.r[5], p.r[5]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[5] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[8] = p.lo;
                p.r[31] = 0x800F78DC;
                p.r[4] = p.r[5].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f78dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F78DC => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F78F4 } else { 0x800F78F0 };
            }
            0x800F78F0 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800F78F4;
            }
            0x800F78F4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F7904;
                p.pc = 0x80140E04;
                return;
            }
            0x800F7904 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000048A);
                p.w16(p.r[16].wrapping_add(0x0000048A), p.r[2] as u16);
                p.r[31] = 0x800F7914;
                p.pc = 0x80156B1C;
                return;
            }
            0x800F7914 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000451)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F79A4 } else { 0x800F7924 };
            }
            0x800F7924 => {
                p.cycles += 32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[3]);
                p.pc = 0x800F7A94;
            }
            0x800F79A4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000450)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7A34 } else { 0x800F79B4 };
            }
            0x800F79B4 => {
                p.cycles += 32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[3]);
                p.pc = 0x800F7A94;
            }
            0x800F7A34 => {
                p.cycles += 24;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[2]);
                p.pc = 0x800F7A94;
            }
            0x800F7A94 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000488)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000048C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000048C), p.r[2] as u16);
                p.r[31] = 0x800F7AB0;
                p.pc = 0x80156B1C;
                return;
            }
            0x800F7AB0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F7ACC } else { 0x800F7AC8 };
            }
            0x800F7AC8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F7ACC;
            }
            0x800F7ACC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1593 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F7AE4 } else { 0x800F7AD8 };
            }
            0x800F7AD8 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000452), p.r[2] as u8);
                p.pc = 0x800F7AE8;
            }
            0x800F7AE4 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000452), 0u32 as u8);
                p.pc = 0x800F7AE8;
            }
            0x800F7AE8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F7B00 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x800F7B28;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x800F7D54;
                return;
            }
            0x800F7B28 => {
                p.cycles += 21;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[7] = 0x7FFF0000;
                p.r[7] = p.r[7] | 0xFFFF;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[11] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[9] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[3] = p.r[3] ^ 0x2;
                p.r[3] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 24;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[7] = p.r[3] & p.r[7];
                p.pc = if b_taken { 0x800F7CFC } else { 0x800F7B7C };
                if b_taken { return; }
            }
            0x800F7B7C => {
                p.cycles += 1;
                p.r[10] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F7B80;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7b80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F7B80 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[10].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800F7BC8 } else { 0x800F7BA0 };
            }
            0x800F7BA0 => {
                p.cycles += 2;
                let b_taken = (p.r[11] as i32) < 0;
                p.r[2] = p.r[5] << 1;
                p.pc = if b_taken { 0x800F7BC8 } else { 0x800F7BA8 };
            }
            0x800F7BA8 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[11];
                p.pc = if b_taken { 0x800F7CE0 } else { 0x800F7BC8 };
            }
            0x800F7BC8 => {
                p.cycles += 30;
                p.r[4] = p.r[5] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[6] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r[17].wrapping_add(p.r[8]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[13] = p.lo;
                p.r[4] = p.r[6].wrapping_add(p.r[13]);
                p.r[6] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800F7C8C } else { 0x800F7C40 };
            }
            0x800F7C40 => {
                p.cycles += 3;
                p.r[2] = if (p.r[7] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7CE0 } else { 0x800F7C4C };
            }
            0x800F7C4C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800F7C80 } else { 0x800F7C64 };
            }
            0x800F7C64 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7CE0 } else { 0x800F7C80 };
            }
            0x800F7C80 => {
                p.cycles += 3;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F7CDC;
            }
            0x800F7C8C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7CE0 } else { 0x800F7C94 };
            }
            0x800F7C94 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800F7CB8 } else { 0x800F7CAC };
            }
            0x800F7CAC => {
                p.cycles += 3;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F7CDC;
            }
            0x800F7CB8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F7CE0 } else { 0x800F7CD4 };
            }
            0x800F7CD4 => {
                p.cycles += 2;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = p.r[4].wrapping_add(0x00000050);
                p.pc = 0x800F7CDC;
            }
            0x800F7CDC => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[6]);
                p.pc = 0x800F7CE0;
            }
            0x800F7CE0 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800F7B80 } else { 0x800F7CFC };
                if p.cycles >= p.next_event { return; }
            }
            0x800F7CFC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[9] != p.r[2];
                p.pc = if b_taken { 0x800F7D30 } else { 0x800F7D14 };
            }
            0x800F7D14 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000470), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                p.r[2] = p.r[9].wrapping_add(0u32);
                p.pc = 0x800F7D38;
            }
            0x800F7D30 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x00000470), 0u32 as u16);
                p.r[2] = p.r[9].wrapping_add(0u32);
                p.pc = 0x800F7D38;
            }
            0x800F7D38 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F7D54 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F7D9C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7d9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F7D9C => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F7DBC } else { 0x800F7DAC };
            }
            0x800F7DAC => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000014C);
                p.pc = 0x800F7DC8;
            }
            0x800F7DBC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x000004FC);
                p.pc = 0x800F7DC8;
            }
            0x800F7DC8 => {
                p.cycles += 14;
                p.r[2] = p.r[2] << 16;
                p.r[6] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[20] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x800F7EB4 } else { 0x800F7E00 };
            }
            0x800F7E00 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F7EB4 } else { 0x800F7E14 };
            }
            0x800F7E14 => {
                p.cycles += 16;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFA52E);
                p.r[2] = p.r[20] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = p.r[5].wrapping_add(0xFFFFF66E);
                p.pc = if b_taken { 0x800F7E84 } else { 0x800F7E54 };
            }
            0x800F7E54 => {
                p.cycles += 12;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFB37);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[3] << 24;
                p.r[19] = ((p.r[3] as i32) >> 24) as u32;
                p.pc = 0x800F7EF4;
            }
            0x800F7E84 => {
                p.cycles += 12;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFB37);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x800F7EF4;
            }
            0x800F7EB4 => {
                p.cycles += 16;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFF9B9C);
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[2] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x000004C9);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 24;
                p.r[19] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800F7EF4;
            }
            0x800F7EF4 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 24;
                p.r[30] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x800F7F28 } else { 0x800F7F08 };
            }
            0x800F7F08 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x800F7F30 } else { 0x800F7F28 };
            }
            0x800F7F28 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[20];
                p.pc = if b_taken { 0x800F7F3C } else { 0x800F7F30 };
            }
            0x800F7F30 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.pc = 0x800F8028;
                return;
            }
            0x800F7F3C => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F7FE0 } else { 0x800F7F44 };
                if b_taken { return; }
            }
            0x800F7F44 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[6] as i32) < 5 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7F58 };
                if b_taken { return; }
            }
            0x800F7F58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7F60 };
                if b_taken { return; }
            }
            0x800F7F60 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7F68 };
                if b_taken { return; }
            }
            0x800F7F68 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x42;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F7FC8 } else { 0x800F7F80 };
                if b_taken { return; }
            }
            0x800F7F80 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x44;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F7FCC } else { 0x800F7F98 };
                if b_taken { return; }
            }
            0x800F7F98 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x46;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F7FCC } else { 0x800F7FB0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7fb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F7FB0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x48;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7FC8 };
            }
            0x800F7FC8 => {
                p.cycles += 1;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F7FCC;
            }
            0x800F7FCC => {
                p.cycles += 2;
                p.r[31] = 0x800F7FD4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011566C;
                return;
            }
            0x800F7FD4 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[20] = 0u32 | 0x18;
                p.pc = 0x800F8028;
            }
            0x800F7FE0 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[6] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7FF4 };
            }
            0x800F7FF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8028 } else { 0x800F7FFC };
            }
            0x800F7FFC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F8028 } else { 0x800F8004 };
            }
            0x800F8004 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800F8028 } else { 0x800F8014 };
            }
            0x800F8014 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F8020;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011566C;
                return;
            }
            0x800F8020 => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[20] = 0u32 | 0x3;
                p.pc = 0x800F8028;
            }
            0x800F8028 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F81AC } else { 0x800F8038 };
                if b_taken { return; }
            }
            0x800F8038 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F8180 } else { 0x800F8054 };
                if b_taken { return; }
            }
            0x800F8054 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x800F8124 } else { 0x800F806C };
                if b_taken { return; }
            }
            0x800F806C => {
                p.cycles += 11;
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
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F811C } else { 0x800F8098 };
            }
            0x800F8098 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[19]);
                p.pc = 0x800F809C;
            }
            0x800F809C => {
                p.cycles += 19;
                p.r[18] = p.r[2] << 3;
                p.r[2] = p.r[16] << 1;
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DF2);
                p.r[3] = p.r[18].wrapping_add(p.r[7]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[30];
                p.pc = if b_taken { 0x800F8100 } else { 0x800F80E8 };
            }
            0x800F80E8 => {
                p.cycles += 3;
                p.r[21] = p.r[3].wrapping_add(0u32);
                p.r[31] = 0x800F80F4;
                p.r[20] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80155370;
                return;
            }
            0x800F80F4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F811C } else { 0x800F8100 };
            }
            0x800F8100 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800F809C } else { 0x800F811C };
                if p.cycles >= p.next_event { return; }
            }
            0x800F811C => {
                p.cycles += 2;
                p.r[19] = p.r[21].wrapping_add(0u32);
                p.r[2] = p.r[21] << 1;
                p.pc = 0x800F8124;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8124(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8124 => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[23].wrapping_add(0x00000000), p.r[3]);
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
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F833C } else { 0x800F8178 };
                if b_taken { return; }
            }
            0x800F8178 => {
                p.cycles += 2;
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800F8338;
                return;
            }
            0x800F8180 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000020));
                                p.w32(p.r[23].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000024));
                                p.w32(p.r[23].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[23].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F833C;
                return;
            }
            0x800F81AC => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                p.pc = if b_taken { 0x800F8218 } else { 0x800F81D0 };
            }
            0x800F81D0 => {
                p.cycles += 18;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[23].wrapping_add(0x00000000), p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[23].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.pc = 0x800F8330;
                return;
            }
            0x800F8218 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22].wrapping_add(0x00000050);
                p.pc = if b_taken { 0x800F82EC } else { 0x800F8234 };
            }
            0x800F8234 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F82EC } else { 0x800F8250 };
            }
            0x800F8250 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F826C } else { 0x800F8268 };
            }
            0x800F8268 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F826C;
            }
            0x800F826C => {
                p.cycles += 10;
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
                p.pc = if b_taken { 0x800F82A0 } else { 0x800F8294 };
            }
            0x800F8294 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000B8));
                p.pc = 0x800F82B0;
            }
            0x800F82A0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800F82B0;
            }
            0x800F82B0 => {
                p.cycles += 3;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F82C0 } else { 0x800F82BC };
            }
            0x800F82BC => {
                p.cycles += 1;
                p.on_break(0x800F82BC);
                return;
            }
            0x800F82C0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F82D8 } else { 0x800F82CC };
            }
            0x800F82CC => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x800F82D8 } else { 0x800F82D4 };
            }
            0x800F82D4 => {
                p.cycles += 1;
                p.on_break(0x800F82D4);
                return;
            }
            0x800F82D8 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r[22].wrapping_add(0x00000050);
                p.pc = 0x800F82EC;
            }
            0x800F82EC => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F82F8;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80154118;
                return;
            }
            0x800F82F8 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[23].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800F8330;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8330(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8330 => {
                p.cycles += 2;
                p.w32(p.r[23].wrapping_add(0x00000008), p.r[2]);
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800F8338;
            }
            0x800F8338 => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F833C;
            }
            0x800F833C => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800F8370 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000028D0);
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
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80141938;
                return;
            }
            0x800F83C4 => {
                p.cycles += 2;
                p.r[31] = 0x800F83CC;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F83CC => {
                p.cycles += 2;
                p.r[31] = 0x800F83D4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800FBC44;
                return;
            }
            0x800F83D4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x24;
                p.r[6] = 0u32 | 0x96;
                p.r[31] = 0x800F83E8;
                p.r[7] = 0u32 | 0x24;
                p.pc = 0x80114284;
                return;
            }
            0x800F83E8 => {
                p.cycles += 19;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F00));
                p.r[4] = 0u32 | 0x2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001E34);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000286C);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0u32 | 0x93;
                p.r[6] = 0u32 | 0x1E;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00001E28);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x800F8434;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x80113A14;
                return;
            }
            0x800F8434 => {
                p.cycles += 2;
                p.r[31] = 0x800F843C;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x801142B0;
                return;
            }
            0x800F843C => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x000028F0);
                p.r[31] = 0x800F846C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F846C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800F847C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F847C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F84A0 } else { 0x800F8494 };
            }
            0x800F8494 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F84A0;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FBE68;
                return;
            }
            0x800F84A0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F84AC;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FD0D0;
                return;
            }
            0x800F84AC => {
                p.cycles += 14;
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
                p.pc = if b_taken { 0x800F84E8 } else { 0x800F84E4 };
            }
            0x800F84E4 => {
                p.cycles += 1;
                p.on_break(0x800F84E4);
                return;
            }
            0x800F84E8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F8500 } else { 0x800F84F4 };
            }
            0x800F84F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F8500 } else { 0x800F84FC };
            }
            0x800F84FC => {
                p.cycles += 1;
                p.on_break(0x800F84FC);
                return;
            }
            0x800F8500 => {
                p.cycles += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800F850C;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

