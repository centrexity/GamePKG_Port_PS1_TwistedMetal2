// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E83BC {
        if v_pc >= 0x800E77D4 && v_pc <= 0x800E7944 { f_800e77d4(p); return; }
        if v_pc >= 0x800E7954 && v_pc <= 0x800E7AD4 { f_800e7954(p); return; }
        if v_pc >= 0x800E7ADC && v_pc <= 0x800E7C70 { f_800e7adc(p); return; }
        if v_pc >= 0x800E7C8C && v_pc <= 0x800E7E18 { f_800e7c8c(p); return; }
        if v_pc >= 0x800E7E2C && v_pc <= 0x800E7F84 { f_800e7e2c(p); return; }
        if v_pc >= 0x800E7F88 && v_pc <= 0x800E8148 { f_800e7f88(p); return; }
        if v_pc >= 0x800E8154 && v_pc <= 0x800E822C { f_800e8154(p); return; }
        if v_pc >= 0x800E8248 && v_pc <= 0x800E83B0 { f_800e8248(p); return; }
    } else {
        if v_pc >= 0x800E83BC && v_pc <= 0x800E84DC { f_800e83bc(p); return; }
        if v_pc >= 0x800E84E4 && v_pc <= 0x800E85DC { f_800e84e4(p); return; }
        if v_pc >= 0x800E85E8 && v_pc <= 0x800E8770 { f_800e85e8(p); return; }
        if v_pc >= 0x800E8784 && v_pc <= 0x800E8960 { f_800e8784(p); return; }
        if v_pc >= 0x800E8974 && v_pc <= 0x800E8B44 { f_800e8974(p); return; }
        if v_pc >= 0x800E8B74 && v_pc <= 0x800E8D8C { f_800e8b74(p); return; }
        if v_pc >= 0x800E8D94 && v_pc <= 0x800E8F20 { f_800e8d94(p); return; }
        if v_pc >= 0x800E8F24 && v_pc <= 0x800E9064 { f_800e8f24(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e77d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E77D4 => {
                p.cycles += 2;
                p.pc = 0x800E77E4;
            }
            0x800E77DC => {
                p.cycles += 2;
                p.r[31] = 0x800E77E4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112100;
                return;
            }
            0x800E77E4 => {
                p.cycles += 2;
                p.r[31] = 0x800E77EC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E77EC => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[3] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E7BB0 } else { 0x800E7810 };
                if b_taken { return; }
            }
            0x800E7810 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E787C } else { 0x800E7820 };
            }
            0x800E7820 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1023 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E78F8 } else { 0x800E7834 };
            }
            0x800E7834 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800E7860 } else { 0x800E785C };
            }
            0x800E785C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                p.pc = 0x800E7860;
            }
            0x800E7860 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.pc = 0x800E78D0;
            }
            0x800E787C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E78F8 } else { 0x800E7890 };
            }
            0x800E7890 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800E78BC } else { 0x800E78B8 };
            }
            0x800E78B8 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                p.pc = 0x800E78BC;
            }
            0x800E78BC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = ((p.r[4] as i32) >> 10) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x800E78D0;
            }
            0x800E78D0 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800E78FC;
            }
            0x800E78F8 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                p.pc = 0x800E78FC;
            }
            0x800E78FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7934 } else { 0x800E790C };
            }
            0x800E790C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7928 };
                if b_taken { return; }
            }
            0x800E7928 => {
                p.cycles += 3;
                p.w8(p.r[20].wrapping_add(0x00000010), 0u32 as u8);
                p.pc = 0x800E7EA0;
                return;
            }
            0x800E7934 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800E79A4 } else { 0x800E7944 };
                if b_taken { return; }
            }
            0x800E7944 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E79A4 } else { 0x800E7954 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7954(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7954 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E79A4 } else { 0x800E7964 };
            }
            0x800E7964 => {
                p.cycles += 8;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x800E7984;
                p.pc = 0x80111DEC;
                return;
            }
            0x800E7984 => {
                p.cycles += 8;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000044));
                p.r[2] = 0u32 | 0x1F4;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800E79A4;
            }
            0x800E79A4 => {
                p.cycles += 8;
                p.w16(p.r[19].wrapping_add(0x00000022), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E79C4 };
                if b_taken { return; }
            }
            0x800E79C4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32 | 0xC;
                p.pc = if b_taken { 0x800E79E4 } else { 0x800E79E0 };
            }
            0x800E79E0 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x4;
                p.pc = 0x800E79E4;
            }
            0x800E79E4 => {
                p.cycles += 2;
                p.r[31] = 0x800E79EC;
                p.pc = 0x80155370;
                return;
            }
            0x800E79EC => {
                p.cycles += 3;
                p.op_divu(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x800E79FC } else { 0x800E79F8 };
            }
            0x800E79F8 => {
                p.cycles += 1;
                p.on_break(0x800E79F8);
                return;
            }
            0x800E79FC => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7A0C };
                if b_taken { return; }
            }
            0x800E7A0C => {
                p.cycles += 2;
                p.r[31] = 0x800E7A14;
                p.pc = 0x80138888;
                return;
            }
            0x800E7A14 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7A20 };
                if b_taken { return; }
            }
            0x800E7A20 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[20].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[18] != p.r[2];
                p.pc = if b_taken { 0x800E7ADC } else { 0x800E7A48 };
                if b_taken { return; }
            }
            0x800E7A48 => {
                p.cycles += 2;
                p.r[31] = 0x800E7A50;
                p.pc = 0x80138888;
                return;
            }
            0x800E7A50 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800E7A60;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7A60 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800E7A70;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7A70 => {
                p.cycles += 20;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[5]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7AC0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7AC0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800E7B94 } else { 0x800E7ACC };
                if b_taken { return; }
            }
            0x800E7ACC => {
                p.cycles += 2;
                p.r[31] = 0x800E7AD4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800E7AD4 => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800E7BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7adc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7ADC => {
                p.cycles += 2;
                p.r[31] = 0x800E7AE4;
                p.pc = 0x80138888;
                return;
            }
            0x800E7AE4 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.r[31] = 0x800E7AF4;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7AF4 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.r[31] = 0x800E7B04;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7B04 => {
                p.cycles += 29;
                p.r[2] = p.r[2] & 0x20;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800E7B78;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x800E7B78 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800E7B94 } else { 0x800E7B84 };
            }
            0x800E7B84 => {
                p.cycles += 2;
                p.r[31] = 0x800E7B8C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800E7B8C => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800E7BA0;
            }
            0x800E7B94 => {
                p.cycles += 2;
                p.r[31] = 0x800E7B9C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800E7B9C => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800E7BA0;
            }
            0x800E7BA0 => {
                p.cycles += 2;
                p.r[31] = 0x800E7BA8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800E7BA8 => {
                p.cycles += 2;
                p.pc = 0x800E7EA0;
                return;
            }
            0x800E7BB0 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = if b_taken { 0x800E7BD4 } else { 0x800E7BB8 };
            }
            0x800E7BB8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = if b_taken { 0x800E7C70 } else { 0x800E7BD4 };
            }
            0x800E7BD4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7BDC };
                if b_taken { return; }
            }
            0x800E7BDC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[18].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[31] = 0x800E7BEC;
                p.pc = 0x8011D15C;
                return;
            }
            0x800E7BEC => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800E7C04;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E5628;
                return;
            }
            0x800E7C04 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800E7C34;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x801116E0;
                return;
            }
            0x800E7C34 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7C58;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = 0x801121D4;
                return;
            }
            0x800E7C58 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000044));
                                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.w8(p.r[20].wrapping_add(0x0000001A), 0u32 as u8);
                p.pc = 0x800E7EA0;
                return;
            }
            0x800E7C70 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -960 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = if b_taken { 0x800E7D08 } else { 0x800E7C8C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7c8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7C8C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7C94 };
                if b_taken { return; }
            }
            0x800E7C94 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000026)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7CA4 };
                if b_taken { return; }
            }
            0x800E7CA4 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.r[31] = 0x800E7CD4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8011160C;
                return;
            }
            0x800E7CD4 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E7CF8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = 0x801121D4;
                return;
            }
            0x800E7CF8 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[20].wrapping_add(0x00000026), p.r[2] as u8);
                p.pc = 0x800E7EA0;
                return;
            }
            0x800E7D08 => {
                p.cycles += 10;
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E7D34 } else { 0x800E7D30 };
            }
            0x800E7D30 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                p.pc = 0x800E7D34;
            }
            0x800E7D34 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1138 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7D9C } else { 0x800E7D5C };
            }
            0x800E7D5C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1934 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7D70 };
                if b_taken { return; }
            }
            0x800E7D70 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1536 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7D90 } else { 0x800E7D84 };
            }
            0x800E7D84 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32 | 0x400;
                p.pc = 0x800E7E94;
                return;
            }
            0x800E7D90 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32 | 0x7F4;
                p.pc = 0x800E7E94;
                return;
            }
            0x800E7D9C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7DF0 } else { 0x800E7DB0 };
            }
            0x800E7DB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7DC4 };
                if b_taken { return; }
            }
            0x800E7DC4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7DE4 } else { 0x800E7DD8 };
            }
            0x800E7DD8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E7E94;
                return;
            }
            0x800E7DE4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32 | 0x400;
                p.pc = 0x800E7E94;
                return;
            }
            0x800E7DF0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7E44 } else { 0x800E7E04 };
                if b_taken { return; }
            }
            0x800E7E04 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -909 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7E18 };
                if b_taken { return; }
            }
            0x800E7E18 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -511 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7E38 } else { 0x800E7E2C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7e2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7E2C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E7E94;
            }
            0x800E7E38 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32 | 0x400;
                p.pc = 0x800E7E94;
            }
            0x800E7E44 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1137 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7E58 };
            }
            0x800E7E58 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1933 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7EA0 } else { 0x800E7E6C };
            }
            0x800E7E6C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < -1535 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7E8C } else { 0x800E7E80 };
            }
            0x800E7E80 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0xFFFFFA00);
                p.pc = 0x800E7E94;
            }
            0x800E7E8C => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0xFFFFF80C);
                p.pc = 0x800E7E94;
            }
            0x800E7E94 => {
                p.cycles += 2;
                p.r[31] = 0x800E7E9C;
                p.r[6] = 0u32 | 0x62;
                p.pc = 0x80156B8C;
                return;
            }
            0x800E7E9C => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x800E7EA0;
            }
            0x800E7EA0 => {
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
            0x800E7ED4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E7EDC => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000004FF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7F20 } else { 0x800E7F04 };
            }
            0x800E7F04 => {
                p.cycles += 2;
                p.r[31] = 0x800E7F0C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EF48C;
                return;
            }
            0x800E7F0C => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800E7F1C;
                p.pc = 0x800F6518;
                return;
            }
            0x800E7F1C => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x000004FF), 0u32 as u8);
                p.pc = 0x800E7F20;
            }
            0x800E7F20 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[31] = 0x800E7F30;
                p.pc = 0x800FF878;
                return;
            }
            0x800E7F30 => {
                p.cycles += 2;
                p.r[31] = 0x800E7F38;
                p.pc = 0x8015532C;
                return;
            }
            0x800E7F38 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[4];
                p.pc = if b_taken { 0x800E80F0 } else { 0x800E7F50 };
                if b_taken { return; }
            }
            0x800E7F50 => {
                p.cycles += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E7F88 } else { 0x800E7F84 };
                if b_taken { return; }
            }
            0x800E7F84 => {
                p.cycles += 1;
                p.on_break(0x800E7F84);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7f88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7F88 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7FA0 } else { 0x800E7F94 };
            }
            0x800E7F94 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E7FA0 } else { 0x800E7F9C };
            }
            0x800E7F9C => {
                p.cycles += 1;
                p.on_break(0x800E7F9C);
                return;
            }
            0x800E7FA0 => {
                p.cycles += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E7FE4 } else { 0x800E7FE0 };
            }
            0x800E7FE0 => {
                p.cycles += 1;
                p.on_break(0x800E7FE0);
                return;
            }
            0x800E7FE4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7FFC } else { 0x800E7FF0 };
            }
            0x800E7FF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E7FFC } else { 0x800E7FF8 };
            }
            0x800E7FF8 => {
                p.cycles += 1;
                p.on_break(0x800E7FF8);
                return;
            }
            0x800E7FFC => {
                p.cycles += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000730)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000510)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E8040 } else { 0x800E803C };
            }
            0x800E803C => {
                p.cycles += 1;
                p.on_break(0x800E803C);
                return;
            }
            0x800E8040 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E8058 } else { 0x800E804C };
            }
            0x800E804C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E8058 } else { 0x800E8054 };
            }
            0x800E8054 => {
                p.cycles += 1;
                p.on_break(0x800E8054);
                return;
            }
            0x800E8058 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000730), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000510), p.r[4] as u16);
                p.r[31] = 0x800E8070;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8070 => {
                p.cycles += 32;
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
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000005C0), p.r[3]);
                p.pc = 0x800E80F0;
            }
            0x800E80F0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8158 } else { 0x800E8100 };
                if b_taken { return; }
            }
            0x800E8100 => {
                p.cycles += 2;
                p.r[31] = 0x800E8108;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8108 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000516)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000516)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E8158 } else { 0x800E812C };
                if b_taken { return; }
            }
            0x800E812C => {
                p.cycles += 7;
                p.w8(p.r[16].wrapping_add(0x00000079), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000518)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E8158 } else { 0x800E8148 };
                if b_taken { return; }
            }
            0x800E8148 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E8154;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x80124C00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8154(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8154 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000518), 0u32 as u16);
                p.pc = 0x800E8158;
            }
            0x800E8158 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x000000E6), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000075), 0u32 as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E81C8 } else { 0x800E8170 };
            }
            0x800E8170 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E81C8 } else { 0x800E8180 };
            }
            0x800E8180 => {
                p.cycles += 2;
                p.r[31] = 0x800E8188;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E8604;
                return;
            }
            0x800E8188 => {
                p.cycles += 2;
                p.r[31] = 0x800E8190;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E88C8;
                return;
            }
            0x800E8190 => {
                p.cycles += 2;
                p.r[31] = 0x800E8198;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EC3A4;
                return;
            }
            0x800E8198 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E81B0 } else { 0x800E81A8 };
            }
            0x800E81A8 => {
                p.cycles += 2;
                p.r[31] = 0x800E81B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9950;
                return;
            }
            0x800E81B0 => {
                p.cycles += 2;
                p.r[31] = 0x800E81B8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E8A84;
                return;
            }
            0x800E81B8 => {
                p.cycles += 2;
                p.r[31] = 0x800E81C0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3BB8;
                return;
            }
            0x800E81C0 => {
                p.cycles += 2;
                p.pc = 0x800E81DC;
            }
            0x800E81C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E81DC } else { 0x800E81D8 };
            }
            0x800E81D8 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.pc = 0x800E81DC;
            }
            0x800E81DC => {
                p.cycles += 2;
                p.r[31] = 0x800E81E4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E8F38;
                return;
            }
            0x800E81E4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800E83D0 } else { 0x800E81F4 };
                if b_taken { return; }
            }
            0x800E81F4 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E8208;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E8208 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x800E821C } else { 0x800E8218 };
            }
            0x800E8218 => {
                p.cycles += 1;
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x800E821C;
            }
            0x800E821C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E83BC } else { 0x800E822C };
                if b_taken { return; }
            }
            0x800E822C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.pc = if b_taken { 0x800E83BC } else { 0x800E8248 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8248(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8248 => {
                p.cycles += 2;
                p.r[31] = 0x800E8250;
                p.r[5] = 0u32 | 0x19;
                p.pc = 0x800FE478;
                return;
            }
            0x800E8250 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000071), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E83D0 } else { 0x800E826C };
                if b_taken { return; }
            }
            0x800E826C => {
                p.cycles += 2;
                p.r[31] = 0x800E8274;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8274 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8290 } else { 0x800E828C };
            }
            0x800E828C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x800E8290;
            }
            0x800E8290 => {
                p.cycles += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E82D0 } else { 0x800E82CC };
            }
            0x800E82CC => {
                p.cycles += 1;
                p.on_break(0x800E82CC);
                return;
            }
            0x800E82D0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E82E8 } else { 0x800E82DC };
            }
            0x800E82DC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E82E8 } else { 0x800E82E4 };
            }
            0x800E82E4 => {
                p.cycles += 1;
                p.on_break(0x800E82E4);
                return;
            }
            0x800E82E8 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E83D0 } else { 0x800E82FC };
                if b_taken { return; }
            }
            0x800E82FC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000624)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8384 } else { 0x800E8318 };
            }
            0x800E8318 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000066C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8384 } else { 0x800E8334 };
            }
            0x800E8334 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006B4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8384 } else { 0x800E8350 };
            }
            0x800E8350 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8384 } else { 0x800E836C };
            }
            0x800E836C => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xB;
                p.r[31] = 0x800E837C;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E837C => {
                p.cycles += 2;
                p.pc = 0x800E83D0;
                return;
            }
            0x800E8384 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -9759 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E83D0 } else { 0x800E8398 };
                if b_taken { return; }
            }
            0x800E8398 => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E83B0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800E83B0 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.pc = 0x800E83D0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e83bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E83BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000071)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E83D0 } else { 0x800E83CC };
            }
            0x800E83CC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000071), 0u32 as u8);
                p.pc = 0x800E83D0;
            }
            0x800E83D0 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E83E4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80114B70;
                return;
            }
            0x800E83E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E84B8 } else { 0x800E83F4 };
            }
            0x800E83F4 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8470 } else { 0x800E840C };
            }
            0x800E840C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8438 } else { 0x800E841C };
            }
            0x800E841C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8438 } else { 0x800E842C };
            }
            0x800E842C => {
                p.cycles += 3;
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x800E84B8;
            }
            0x800E8438 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8460 } else { 0x800E8450 };
            }
            0x800E8450 => {
                p.cycles += 2;
                p.r[31] = 0x800E8458;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F4058;
                return;
            }
            0x800E8458 => {
                p.cycles += 2;
                p.pc = 0x800E84B8;
            }
            0x800E8460 => {
                p.cycles += 2;
                p.r[31] = 0x800E8468;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F4CC0;
                return;
            }
            0x800E8468 => {
                p.cycles += 2;
                p.pc = 0x800E84B8;
            }
            0x800E8470 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E84B8 } else { 0x800E8480 };
            }
            0x800E8480 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E84A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x800E84A0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000850));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000850));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800E84B8;
            }
            0x800E84B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E84E4 } else { 0x800E84C8 };
                if b_taken { return; }
            }
            0x800E84C8 => {
                p.cycles += 2;
                p.r[31] = 0x800E84D0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DF3EC;
                return;
            }
            0x800E84D0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E84DC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DF594;
                return;
            }
            0x800E84DC => {
                p.cycles += 2;
                p.pc = 0x800E84FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e84e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E84E4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000053E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000744), p.r[3]);
                p.pc = 0x800E84FC;
            }
            0x800E84FC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E8514 } else { 0x800E8510 };
            }
            0x800E8510 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E8514;
            }
            0x800E8514 => {
                p.cycles += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000047E), p.r[3] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8554 } else { 0x800E852C };
            }
            0x800E852C => {
                p.cycles += 2;
                p.r[31] = 0x800E8534;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011EC0C;
                return;
            }
            0x800E8534 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E85A0 } else { 0x800E8548 };
            }
            0x800E8548 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000008B), p.r[2] as u8);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E85A4;
            }
            0x800E8554 => {
                p.cycles += 2;
                p.r[31] = 0x800E855C;
                p.pc = 0x8011ECC4;
                return;
            }
            0x800E855C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800E857C } else { 0x800E8570 };
            }
            0x800E8570 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E85A4;
            }
            0x800E857C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E8588;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011EC0C;
                return;
            }
            0x800E8588 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E85A4 } else { 0x800E859C };
            }
            0x800E859C => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000008B), 0u32 as u8);
                p.pc = 0x800E85A0;
            }
            0x800E85A0 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E85A4;
            }
            0x800E85A4 => {
                p.cycles += 2;
                p.r[31] = 0x800E85AC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114F24;
                return;
            }
            0x800E85AC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000598));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E85D4 } else { 0x800E85BC };
            }
            0x800E85BC => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E85CC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800FFEFC;
                return;
            }
            0x800E85CC => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x00000598), 0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E85D4;
            }
            0x800E85D4 => {
                p.cycles += 2;
                p.r[31] = 0x800E85DC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DFA20;
                return;
            }
            0x800E85DC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E85E8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DE4E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e85e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E85E8 => {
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
            0x800E8604 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E862C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E862C => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8648 } else { 0x800E863C };
            }
            0x800E863C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.pc = 0x800E8650;
            }
            0x800E8648 => {
                p.cycles += 2;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.pc = 0x800E8650;
            }
            0x800E8650 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E8688;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E8688 => {
                p.cycles += 11;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8730 } else { 0x800E86B4 };
            }
            0x800E86B4 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E86EC } else { 0x800E86CC };
            }
            0x800E86CC => {
                p.cycles += 2;
                p.r[31] = 0x800E86D4;
                p.pc = 0x8015531C;
                return;
            }
            0x800E86D4 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000046C), p.r[3] as u16);
                p.pc = 0x800E872C;
            }
            0x800E86EC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8728 } else { 0x800E8704 };
            }
            0x800E8704 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                p.r[31] = 0x800E8710;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8710 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000046E), p.r[3] as u16);
                p.pc = 0x800E8730;
            }
            0x800E8728 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                p.pc = 0x800E872C;
            }
            0x800E872C => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000046E), 0u32 as u16);
                p.pc = 0x800E8730;
            }
            0x800E8730 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E874C } else { 0x800E8740 };
            }
            0x800E8740 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800E874C;
            }
            0x800E874C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4320 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8784 } else { 0x800E8760 };
                if b_taken { return; }
            }
            0x800E8760 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8894 } else { 0x800E8770 };
                if b_taken { return; }
            }
            0x800E8770 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E8894 } else { 0x800E8784 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8784(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8784 => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[3] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E87B0 } else { 0x800E87A4 };
            }
            0x800E87A4 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000035), p.r[3] as u8);
                p.pc = 0x800E87B4;
            }
            0x800E87B0 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000035), 0u32 as u8);
                p.pc = 0x800E87B4;
            }
            0x800E87B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E87DC } else { 0x800E87D0 };
            }
            0x800E87D0 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000036), p.r[2] as u8);
                p.pc = 0x800E87E0;
            }
            0x800E87DC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000036), 0u32 as u8);
                p.pc = 0x800E87E0;
            }
            0x800E87E0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E880C } else { 0x800E87FC };
            }
            0x800E87FC => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000037), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000038), p.r[2] as u8);
                p.pc = 0x800E8858;
            }
            0x800E880C => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x00000037), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8838 } else { 0x800E882C };
            }
            0x800E882C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000038), p.r[2] as u8);
                p.pc = 0x800E8858;
            }
            0x800E8838 => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x00000038), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8868 } else { 0x800E8858 };
            }
            0x800E8858 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000039), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000003A), p.r[2] as u8);
                p.pc = 0x800E88B0;
            }
            0x800E8868 => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x00000039), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E88AC } else { 0x800E8888 };
            }
            0x800E8888 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000003A), p.r[2] as u8);
                p.pc = 0x800E88B0;
            }
            0x800E8894 => {
                p.cycles += 6;
                p.w8(p.r[16].wrapping_add(0x00000034), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000035), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000036), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000037), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000038), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000039), 0u32 as u8);
                p.pc = 0x800E88AC;
            }
            0x800E88AC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000003A), 0u32 as u8);
                p.pc = 0x800E88B0;
            }
            0x800E88B0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E88C8 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                p.r[4] = p.r[16].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[31] = 0x800E88F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800E88F8 => {
                p.cycles += 26;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E4));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x800E8960;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E8960 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x000004C4), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8990 } else { 0x800E8974 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8974(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8974 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E89A0 } else { 0x800E8990 };
            }
            0x800E8990 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x0000045B), 0u32 as u8);
                p.pc = 0x800E89A0;
            }
            0x800E89A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E89B4 } else { 0x800E89B0 };
            }
            0x800E89B0 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x800E89B4;
            }
            0x800E89B4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800E89C4;
                p.pc = 0x80140E04;
                return;
            }
            0x800E89C4 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000494);
                p.w16(p.r[16].wrapping_add(0x00000494), p.r[2] as u16);
                p.r[31] = 0x800E89D4;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E89D4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E89E8 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004EC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004F0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E8A38;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E8A38 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x000004CC), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8A50 } else { 0x800E8A4C };
            }
            0x800E8A4C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800E8A50;
            }
            0x800E8A50 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800E8A60;
                p.pc = 0x80140E04;
                return;
            }
            0x800E8A60 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000048E);
                p.w16(p.r[16].wrapping_add(0x0000048E), p.r[2] as u16);
                p.r[31] = 0x800E8A70;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E8A70 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E8A84 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8B08 } else { 0x800E8ABC };
            }
            0x800E8ABC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000588)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E8B08 } else { 0x800E8AD0 };
            }
            0x800E8AD0 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800E8ADC;
                p.pc = 0x80138888;
                return;
            }
            0x800E8ADC => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.pc = 0x800E8B08;
            }
            0x800E8B08 => {
                p.cycles += 2;
                p.r[31] = 0x800E8B10;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8B10 => {
                p.cycles += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8D30 } else { 0x800E8B44 };
                if b_taken { return; }
            }
            0x800E8B44 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000005A0));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000536)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E8B78 } else { 0x800E8B74 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8b74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8B74 => {
                p.cycles += 1;
                p.on_break(0x800E8B74);
                return;
            }
            0x800E8B78 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E8B90 } else { 0x800E8B84 };
            }
            0x800E8B84 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E8B90 } else { 0x800E8B8C };
            }
            0x800E8B8C => {
                p.cycles += 1;
                p.on_break(0x800E8B8C);
                return;
            }
            0x800E8B90 => {
                p.cycles += 5;
                p.r[18] = p.lo;
                                p.r[2] = if (p.r[18] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8BA8 } else { 0x800E8BA4 };
            }
            0x800E8BA4 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x64;
                p.pc = 0x800E8BA8;
            }
            0x800E8BA8 => {
                p.cycles += 31;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000578)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000057A)) as u32;
                p.r[4] = 0u32 | 0x64;
                p.r[19] = p.r[4].wrapping_sub(p.r[18]);
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[19], p.r[3]);
                p.r[3] = p.lo;
                p.r[17] = 0x51EB0000;
                p.r[17] = p.r[17] | 0x851F;
                p.op_mult(p.r[2], p.r[17]);
                p.r[6] = p.hi;
                                                p.op_mult(p.r[3], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[6] as i32) >> 5) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000580), p.r[4] as u16);
                p.r[31] = 0x800E8C24;
                p.pc = 0x80138888;
                return;
            }
            0x800E8C24 => {
                p.cycles += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[3] = p.hi;
                p.r[4] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000580)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8C78 } else { 0x800E8C68 };
            }
            0x800E8C68 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000582)) as u32;
                p.pc = 0x800E8D18;
            }
            0x800E8C78 => {
                p.cycles += 33;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000057C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000057E)) as u32;
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[19], p.r[3]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                                                p.op_mult(p.r[3], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[8] as i32) >> 5) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 5) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000580)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E8D0C } else { 0x800E8CFC };
            }
            0x800E8CFC => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                p.pc = 0x800E8D18;
            }
            0x800E8D0C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000586)) as u32;
                p.pc = 0x800E8D18;
            }
            0x800E8D18 => {
                p.cycles += 6;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.pc = 0x800E8DDC;
                return;
            }
            0x800E8D30 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8DDC } else { 0x800E8D40 };
                if b_taken { return; }
            }
            0x800E8D40 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 1201 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E8D9C } else { 0x800E8D54 };
                if b_taken { return; }
            }
            0x800E8D54 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32 | 0x800;
                p.pc = if b_taken { 0x800E8D9C } else { 0x800E8D64 };
                if b_taken { return; }
            }
            0x800E8D64 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0x00020000;
                p.r[2] = p.r[2] | 0x1340;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E8D80 } else { 0x800E8D7C };
            }
            0x800E8D7C => {
                p.cycles += 1;
                p.on_break(0x800E8D7C);
                return;
            }
            0x800E8D80 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E8D98 } else { 0x800E8D8C };
                if b_taken { return; }
            }
            0x800E8D8C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E8D98 } else { 0x800E8D94 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8d94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8D94 => {
                p.cycles += 1;
                p.on_break(0x800E8D94);
                return;
            }
            0x800E8D98 => {
                p.cycles += 1;
                p.r[3] = p.lo;
                p.pc = 0x800E8D9C;
            }
            0x800E8D9C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E8DB8 } else { 0x800E8DB4 };
            }
            0x800E8DB4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E8DB8;
            }
            0x800E8DB8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E8DDC } else { 0x800E8DC4 };
            }
            0x800E8DC4 => {
                p.cycles += 6;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000584)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800E8DDC;
            }
            0x800E8DDC => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E8DFC => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000083), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8EA8 } else { 0x800E8E20 };
            }
            0x800E8E20 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000524), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8E80 } else { 0x800E8E50 };
            }
            0x800E8E50 => {
                p.cycles += 2;
                p.r[31] = 0x800E8E58;
                p.pc = 0x80155370;
                return;
            }
            0x800E8E58 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E8EB0 } else { 0x800E8E68 };
            }
            0x800E8E68 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005A0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                p.pc = 0x800E8EB0;
            }
            0x800E8E80 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8EB0 } else { 0x800E8E9C };
            }
            0x800E8E9C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000083), p.r[2] as u8);
                p.pc = 0x800E8EB0;
            }
            0x800E8EA8 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x00000524), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000045A), 0u32 as u8);
                p.pc = 0x800E8EB0;
            }
            0x800E8EB0 => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x00000474), 0u32 as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8EE0 } else { 0x800E8EC4 };
            }
            0x800E8EC4 => {
                p.cycles += 7;
                p.w8(p.r[16].wrapping_add(0x0000003D), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000574)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.w16(p.r[16].wrapping_add(0x00000572), p.r[2] as u16);
                p.r[31] = 0x800E8EE0;
                p.pc = 0x800FF878;
                return;
            }
            0x800E8EE0 => {
                p.cycles += 9;
                p.w16(p.r[16].wrapping_add(0x0000046C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000046E), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8F20 } else { 0x800E8F04 };
            }
            0x800E8F04 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000524), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                p.pc = 0x800E8F24;
                return;
            }
            0x800E8F20 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.pc = 0x800E8F24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e8f24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E8F24 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E8F38 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800E8F50;
                p.r[4] = p.r[16].wrapping_add(0x00000044);
                p.pc = 0x800EC938;
                return;
            }
            0x800E8F50 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000458)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E8FE4 } else { 0x800E8F60 };
            }
            0x800E8F60 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E8F80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E8F80 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E8F94 } else { 0x800E8F90 };
            }
            0x800E8F90 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E8F94;
            }
            0x800E8F94 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E8FE4 } else { 0x800E8FA0 };
            }
            0x800E8FA0 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), p.r[2] as u8);
                p.r[31] = 0x800E8FAC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E8FAC => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000472), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E8FE4 } else { 0x800E8FD8 };
            }
            0x800E8FD8 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000458), 0u32 as u8);
                p.r[31] = 0x800E8FE4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9504;
                return;
            }
            0x800E8FE4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E901C } else { 0x800E8FF4 };
            }
            0x800E8FF4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E901C } else { 0x800E9004 };
            }
            0x800E9004 => {
                p.cycles += 2;
                p.r[31] = 0x800E900C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E900C => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000472), p.r[3] as u16);
                p.pc = 0x800E901C;
            }
            0x800E901C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0xBB8;
                p.pc = if b_taken { 0x800E9040 } else { 0x800E902C };
            }
            0x800E902C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9040 } else { 0x800E903C };
            }
            0x800E903C => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x258;
                p.pc = 0x800E9040;
            }
            0x800E9040 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9064 } else { 0x800E905C };
            }
            0x800E905C => {
                p.cycles += 2;
                p.r[31] = 0x800E9064;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EC890;
                return;
            }
            0x800E9064 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E90AC } else { 0x800E9080 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

