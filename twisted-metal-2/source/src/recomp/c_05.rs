// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D7204 {
        if v_pc < 0x800D6A50 {
            if v_pc >= 0x800D6000 && v_pc <= 0x800D6188 { f_800d6000(p); return; }
            if v_pc >= 0x800D61B8 && v_pc <= 0x800D630C { f_800d61b8(p); return; }
            if v_pc >= 0x800D6310 && v_pc <= 0x800D6544 { f_800d6310(p); return; }
            if v_pc >= 0x800D6558 && v_pc <= 0x800D67CC { f_800d6558(p); return; }
            if v_pc >= 0x800D67EC && v_pc <= 0x800D6A44 { f_800d67ec(p); return; }
        } else {
            if v_pc >= 0x800D6A50 && v_pc <= 0x800D6BCC { f_800d6a50(p); return; }
            if v_pc >= 0x800D6BD4 && v_pc <= 0x800D6D54 { f_800d6bd4(p); return; }
            if v_pc >= 0x800D6D74 && v_pc <= 0x800D6F80 { f_800d6d74(p); return; }
            if v_pc >= 0x800D6F90 && v_pc <= 0x800D70E0 { f_800d6f90(p); return; }
            if v_pc >= 0x800D70E4 && v_pc <= 0x800D71FC { f_800d70e4(p); return; }
        }
    } else {
        if v_pc < 0x800D77C0 {
            if v_pc >= 0x800D7204 && v_pc <= 0x800D731C { f_800d7204(p); return; }
            if v_pc >= 0x800D7320 && v_pc <= 0x800D7434 { f_800d7320(p); return; }
            if v_pc >= 0x800D7440 && v_pc <= 0x800D755C { f_800d7440(p); return; }
            if v_pc >= 0x800D7578 && v_pc <= 0x800D769C { f_800d7578(p); return; }
            if v_pc >= 0x800D76A0 && v_pc <= 0x800D77B0 { f_800d76a0(p); return; }
        } else {
            if v_pc >= 0x800D77C0 && v_pc <= 0x800D78F8 { f_800d77c0(p); return; }
            if v_pc >= 0x800D78FC && v_pc <= 0x800D7A4C { f_800d78fc(p); return; }
            if v_pc >= 0x800D7A84 && v_pc <= 0x800D7B6C { f_800d7a84(p); return; }
            if v_pc >= 0x800D7B78 && v_pc <= 0x800D7CB8 { f_800d7b78(p); return; }
            if v_pc >= 0x800D7CC0 && v_pc <= 0x800D7FA4 { f_800d7cc0(p); return; }
            if v_pc >= 0x800D7FB4 && v_pc <= 0x800D7FF0 { f_800d7fb4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800d6000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6000 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D600C } else { 0x800D6008 };
            }
            0x800D6008 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D600C;
            }
            0x800D600C => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB7F, 0, p.r[2] as u16);
                p.r[31] = 0x800D6020;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6020 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D602C } else { 0x800D6028 };
            }
            0x800D6028 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D602C;
            }
            0x800D602C => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB7F, 16, p.r[2] as u16);
                p.r[2] = 0x00000FFF;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB80, 0, p.r[2] as u16);
                p.r[31] = 0x800D604C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D604C => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000064);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB75, 0, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB74, 8, 0u32 as u8);
                p.r[31] = 0x800D606C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D606C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D608C } else { 0x800D6078 };
            }
            0x800D6078 => {
                cyc += 2;
                p.r[31] = 0x800D6080;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6080 => {
                cyc += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = 0xA003C017;
                cur_pc = 0x800D60A0;
            }
            0x800D608C => {
                cyc += 2;
                p.r[31] = 0x800D6094;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6094 => {
                cyc += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = 0xA003C017;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D60A0;
            }
            0x800D60A0 => {
                cyc += 10;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.hi;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB7A, 0, p.r[3] as u16);
                p.r[31] = 0x800D60C8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D60C8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D60E8 } else { 0x800D60D4 };
            }
            0x800D60D4 => {
                cyc += 2;
                p.r[31] = 0x800D60DC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D60DC => {
                cyc += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = 0xA003C017;
                cur_pc = 0x800D60FC;
            }
            0x800D60E8 => {
                cyc += 2;
                p.r[31] = 0x800D60F0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D60F0 => {
                cyc += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = 0xA003C017;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D60FC;
            }
            0x800D60FC => {
                cyc += 12;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.hi;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[3] as u16);
                p.r[2] = 0xFFFFFFFA;
                p.w16(p.r[16].wrapping_add(0x00000020), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                cur_pc = 0x800D612C;
            }
            0x800D612C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6140 => {
                cyc += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB73] >> 8) & 0xFF;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 8, p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB73] >> 8) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) > 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x800D6178 } else { 0x800D6170 };
            }
            0x800D6170 => {
                cyc += 2;
                p.r[31] = 0x800D6178;
                p.cycles = cyc; p.pc = 0x800D5F94; return;
            }
            0x800D6178 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6188 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = 0x801B0000;
                p.r[19] = 0x801B2DCC;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.ram[0x6CB73] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D65CC } else { 0x800D61B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d61b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D61B8 => {
                cyc += 19;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB74] >> 16;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB74, 16, p.r[2] as u16);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB74] >> 16;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB73] >> 24) & 0xFF;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 24, p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x800D620C } else { 0x800D6204 };
            }
            0x800D6204 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 24, p.r[2] as u8);
                cur_pc = 0x800D620C;
            }
            0x800D620C => {
                cyc += 2;
                p.r[31] = 0x800D6214;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6214 => {
                cyc += 8;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB73] >> 24) & 0xFF;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D6238 } else { 0x800D6234 };
            }
            0x800D6234 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D6234); return;
            }
            0x800D6238 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D6250 } else { 0x800D6244 };
            }
            0x800D6244 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D6250 } else { 0x800D624C };
            }
            0x800D624C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D624C); return;
            }
            0x800D6250 => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x800D631C; return; }
                cur_pc = 0x800D6260;
            }
            0x800D6260 => {
                cyc += 4;
                p.r[5] = 0x00000052;
                p.r[6] = 0x00000052;
                p.r[31] = 0x800D6270;
                p.r[7] = 0x00000052;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D6270 => {
                cyc += 2;
                p.r[31] = 0x800D6278;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6278 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D6294 } else { 0x800D6284 };
            }
            0x800D6284 => {
                cyc += 2;
                p.r[31] = 0x800D628C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800D628C => {
                cyc += 2;
                cur_pc = 0x800D629C;
            }
            0x800D6294 => {
                cyc += 2;
                p.r[31] = 0x800D629C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D629C => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D631C; return; }
                cur_pc = 0x800D62C0;
            }
            0x800D62C0 => {
                cyc += 3;
                p.r[17] = 0x00000001;
                p.r[18] = 0x801B0000;
                p.r[18] = 0x801B2B6C;
                cur_pc = 0x800D62CC;
            }
            0x800D62CC => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000080;
                p.r[6] = 0x00000080;
                p.r[31] = 0x800D62E0;
                p.r[7] = 0x00000080;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D62E0 => {
                cyc += 2;
                p.r[31] = 0x800D62E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D62E8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D6304 } else { 0x800D62F4 };
            }
            0x800D62F4 => {
                cyc += 2;
                p.r[31] = 0x800D62FC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800D62FC => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D6310; return;
            }
            0x800D6304 => {
                cyc += 2;
                p.r[31] = 0x800D630C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D630C => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D6310; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6310(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6310 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x800D62CC; return; }
                cur_pc = 0x800D631C;
            }
            0x800D631C => {
                cyc += 8;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D63F8 } else { 0x800D633C };
            }
            0x800D633C => {
                cyc += 19;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[5] = p.r[19].wrapping_add(0x00000010);
                p.r[6] = p.r[19].wrapping_add(0x00000030);
                p.r[7] = p.r[19].wrapping_add(0x0000001C);
                p.r[17] = 0x00000001;
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801B2B6C;
                p.r[2] = p.r[19].wrapping_add(0x00000024);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000C8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[31] = 0x800D6388;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800D6388 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[4] = 0x00000BBC;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.r[31] = 0x800D63A4;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D63A4 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x800D63B8;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x800D63B8 => {
                cyc += 4;
                p.r[4] = 0x00000BBB;
                p.r[5] = p.r[17];
                p.r[31] = 0x800D63C8;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D63C8 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000080;
                p.r[6] = 0x00000080;
                p.r[31] = 0x800D63DC;
                p.r[7] = 0x00000080;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D63DC => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D63E8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D63E8 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800D63B8 } else { 0x800D63F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D63F8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D6430 } else { 0x800D641C };
            }
            0x800D641C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x800D6430;
            }
            0x800D6430 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D64F4 } else { 0x800D6464 };
            }
            0x800D6464 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D64F4 } else { 0x800D649C };
            }
            0x800D649C => {
                cyc += 2;
                p.r[31] = 0x800D64A4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D64A4 => {
                cyc += 10;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D64F0 } else { 0x800D64CC };
            }
            0x800D64CC => {
                cyc += 5;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.r[5] = 0x00000052;
                p.r[6] = 0x00000052;
                p.r[31] = 0x800D64E0;
                p.r[7] = 0x00000052;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D64E0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D64EC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D64EC => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x800D64F0;
            }
            0x800D64F0 => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x800D64F4;
            }
            0x800D64F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D6574; return; }
                cur_pc = 0x800D6504;
            }
            0x800D6504 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x800D6574; return; }
                cur_pc = 0x800D6514;
            }
            0x800D6514 => {
                cyc += 4;
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D6524;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D6524 => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D6544;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D6544 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x800D6558;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6558(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6558 => {
                cyc += 4;
                p.r[4] = 0x00000BBD;
                p.r[5] = 0x00000000;
                p.r[31] = 0x800D6568;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D6568 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[19], 0u32 as u8);
                cur_pc = 0x800D6574;
            }
            0x800D6574 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D65CC } else { 0x800D6584 };
            }
            0x800D6584 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D65A4 } else { 0x800D6594 };
            }
            0x800D6594 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[19].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x800D65A4;
            }
            0x800D65A4 => {
                cyc += 9;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D65CC } else { 0x800D65C8 };
            }
            0x800D65C8 => {
                cyc += 1;
                p.w8(p.r[19], 0u32 as u8);
                cur_pc = 0x800D65CC;
            }
            0x800D65CC => {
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
            0x800D65EC => {
                cyc += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = ((p.ram[0x6CB74] >> 8) as i8 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D65FC => {
                cyc += 15;
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = p.r[5] << 4;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B5C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B60), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B64), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6638 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE4), p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE8), p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFEC), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D667C => {
                cyc += 7;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AAFDC;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6698 => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE0B];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D66C0 } else { 0x800D66BC };
            }
            0x800D66BC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D66C0;
            }
            0x800D66C0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D6700 } else { 0x800D66CC };
            }
            0x800D66CC => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE0C];
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D66EC } else { 0x800D66E8 };
            }
            0x800D66E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D66EC;
            }
            0x800D66EC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D6700 } else { 0x800D66F8 };
            }
            0x800D66F8 => {
                cyc += 2;
                p.r[31] = 0x800D6700;
                p.cycles = cyc; p.pc = 0x800D6710; return;
            }
            0x800D6700 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6710 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801AB810;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.ram[0x6AE04];
                p.r[3] = 0x00FF0000;
                p.r[3] = 0x00FF00FF;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800D67EC; return; }
                cur_pc = 0x800D673C;
            }
            0x800D673C => {
                cyc += 8;
                p.w8(p.r[16], p.r[2] as u8);
                p.r[2] = 0x00000014;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE06, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 8, p.r[2] as u8);
                p.r[31] = 0x800D675C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D675C => {
                cyc += 28;
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.r[6] = 0x801B0000;
                p.r[6] = p.ram[0x6AE0C];
                p.op_mult(p.r[2], p.r[3]);
                p.r[7] = 0x801B0000;
                p.r[7] = p.ram[0x6AE0D];
                p.r[4] = p.r[16].wrapping_add(0x0000001C);
                p.r[3] = 0x0000004B;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE05, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE05, 16, p.r[3] as u16);
                p.r[6] = p.r[6].wrapping_add(0x00000258);
                p.r[7] = p.r[7].wrapping_add(0x00000320);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0C, p.r[6]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0D, p.r[7]);
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 8) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000032);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE06, 16, p.r[3] as u16);
                p.r[31] = 0x800D67CC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D67CC => {
                cyc += 8;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6AE07];
                p.r[4] = p.r[16].wrapping_add(0x00000028);
                p.r[2] = 0x00000540;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0D, p.r[2]);
                p.r[31] = 0x800D67EC;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d67ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D67EC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6800 => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6AE04] as i8 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x800D6D34; return; }
                cur_pc = 0x800D6824;
            }
            0x800D6824 => {
                cyc += 15;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE06] & 0xFFFF;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6AE04] >> 8) & 0xFF;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 8, p.r[2] as u8);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE06, 0, p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800D6868 } else { 0x800D6860 };
            }
            0x800D6860 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 8, p.r[2] as u8);
                cur_pc = 0x800D6868;
            }
            0x800D6868 => {
                cyc += 7;
                p.r[4] = 0x801B0000;
                p.r[4] = ((p.ram[0x6AE06] >> 16) as i16 as i32) as u32;
                p.r[2] = p.r[3] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0x0000000C);
                if b_taken { p.cycles = cyc; p.pc = 0x800D6AEC; return; }
                cur_pc = 0x800D6884;
            }
            0x800D6884 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D68DC } else { 0x800D6890 };
            }
            0x800D6890 => {
                cyc += 19;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE07];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE07];
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6AE05] >> 16) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE05] >> 16;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF1);
                cur_pc = 0x800D691C;
            }
            0x800D68DC => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0x00000010);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D6924 } else { 0x800D68EC };
            }
            0x800D68EC => {
                cyc += 12;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE07];
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6AE05] >> 16) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE05] >> 16;
                                p.r[2] = p.r[2].wrapping_add(0x00000004);
                cur_pc = 0x800D691C;
            }
            0x800D691C => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE05, 16, p.r[2] as u16);
                cur_pc = 0x800D6924;
            }
            0x800D6924 => {
                cyc += 6;
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801AB83C;
                p.r[4] = (p.ram[0x6AE0F] as i16 as i32) as u32;
                p.r[5] = 0x0000005B;
                p.r[31] = 0x800D693C;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800D693C => {
                cyc += 25;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE06] & 0xFFFF;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.r[4] = p.r[4] << 16;
                p.r[5] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[3]);
                p.r[6] = 0x801B0000;
                p.r[6] = p.ram[0x6AE05] & 0xFFFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE0E] & 0xFFFF;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[7] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0E, 0, p.r[7] as u16);
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = p.r[7] << 16;
                cur_pc = if b_taken { 0x800D69B0 } else { 0x800D69A0 };
            }
            0x800D69A0 => {
                cyc += 4;
                p.r[2] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE05, 0, p.r[2] as u16);
                p.r[2] = p.r[7] << 16;
                cur_pc = 0x800D69B0;
            }
            0x800D69B0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1093 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000444;
                if b_taken { p.cycles = cyc; p.pc = 0x800D6AD4; return; }
                cur_pc = 0x800D69C0;
            }
            0x800D69C0 => {
                cyc += 9;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0E, 0, p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 0, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 16, p.r[2] as u8);
                p.r[31] = 0x800D69E4;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F600C; return;
            }
            0x800D69E4 => {
                cyc += 2;
                p.r[31] = 0x800D69EC;
                p.cycles = cyc; p.pc = 0x800F603C; return;
            }
            0x800D69EC => {
                cyc += 2;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8018148C;
                cur_pc = 0x800D69F4;
            }
            0x800D69F4 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x80162824;
                p.r[31] = 0x800D6A04;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D6D54; return;
            }
            0x800D6A04 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6A10;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6A10 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6A1C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6A1C => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D69F4 } else { 0x800D6A2C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D6A2C => {
                cyc += 3;
                p.r[17] = 0x00000004;
                p.r[16] = 0x80160000;
                p.r[16] = 0x801627A0;
                cur_pc = 0x800D6A38;
            }
            0x800D6A38 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6A44;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6A44 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6A50;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6a50(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6A50 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                if b_taken { p.cycles = cyc; p.pc = 0x800D6A38; return; }
                cur_pc = 0x800D6A60;
            }
            0x800D6A60 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x800D6A74;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x800D6A74 => {
                cyc += 4;
                p.r[4] = 0x00000C80;
                p.r[5] = 0x00000000;
                p.r[31] = 0x800D6A84;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D6A84 => {
                cyc += 5;
                p.r[4] = 0x0000003E;
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x800D6A98;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D6A98 => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x800D6AAC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D6AAC => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000280;
                p.r[31] = 0x800D6AC0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D6AC0 => {
                cyc += 5;
                p.r[4] = 0x0000001E;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000280;
                p.r[31] = 0x800D6AD4;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D6AD4 => {
                cyc += 6;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6AE07];
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AB838;
                p.r[31] = 0x800D6AEC;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800D6AEC => {
                cyc += 2;
                p.r[31] = 0x800D6AF4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6AF4 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6AE04] >> 8) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D6B10 } else { 0x800D6B0C };
            }
            0x800D6B0C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D6B0C); return;
            }
            0x800D6B10 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D6B28 } else { 0x800D6B1C };
            }
            0x800D6B1C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D6B28 } else { 0x800D6B24 };
            }
            0x800D6B24 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D6B24); return;
            }
            0x800D6B28 => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D6C38; return; }
                cur_pc = 0x800D6B38;
            }
            0x800D6B38 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = ((p.ram[0x6AE04] >> 16) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0x00000051;
                if b_taken { p.cycles = cyc; p.pc = 0x800D6C38; return; }
                cur_pc = 0x800D6B4C;
            }
            0x800D6B4C => {
                cyc += 6;
                p.r[16] = 0x80160000;
                p.r[16] = 0x801627DC;
                p.r[4] = 0x801627DC;
                p.r[5] = 0x00000029;
                p.r[31] = 0x800D6B64;
                p.r[7] = 0x00000051;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D6B64 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x0000052C), p.r[4]);
                p.r[31] = 0x800D6B74;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6B74 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000052C));
                p.r[31] = 0x800D6B80;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6B80 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000029;
                p.r[6] = 0x00000051;
                p.r[31] = 0x800D6B94;
                p.r[7] = 0x00000051;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D6B94 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x0000052C), p.r[4]);
                p.r[31] = 0x800D6BA4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6BA4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000052C));
                p.r[31] = 0x800D6BB0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6BB0 => {
                cyc += 7;
                p.r[17] = 0x80160000;
                p.r[17] = 0x80162824;
                p.r[4] = 0x80162824;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8018148C;
                p.r[31] = 0x800D6BCC;
                p.r[5] = 0x8018148C;
                p.cycles = cyc; p.pc = 0x800D6D54; return;
            }
            0x800D6BCC => {
                cyc += 2;
                p.r[31] = 0x800D6BD4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6bd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6BD4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D6BF0 } else { 0x800D6BE0 };
            }
            0x800D6BE0 => {
                cyc += 2;
                p.r[31] = 0x800D6BE8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D6BE8 => {
                cyc += 2;
                p.r[4] = p.r[16];
                cur_pc = 0x800D6BFC;
            }
            0x800D6BF0 => {
                cyc += 2;
                p.r[31] = 0x800D6BF8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D6BF8 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800D6BFC;
            }
            0x800D6BFC => {
                cyc += 2;
                p.r[31] = 0x800D6C04;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6C04 => {
                cyc += 2;
                p.r[31] = 0x800D6C0C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6C0C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800D6C38 } else { 0x800D6C18 };
            }
            0x800D6C18 => {
                cyc += 2;
                p.r[31] = 0x800D6C20;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D6D54; return;
            }
            0x800D6C20 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6C2C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6C2C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6C38;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6C38 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE06] as i16 as i32) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = ((p.ram[0x6AE06] >> 16) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D6D34 } else { 0x800D6C54 };
            }
            0x800D6C54 => {
                cyc += 9;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE07];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                p.r[17] = 0x00000000;
                p.r[16] = 0x80160000;
                p.r[16] = 0x80162770;
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800D6C78;
            }
            0x800D6C78 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6C84;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x800D6C84 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6C90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801121D4; return;
            }
            0x800D6C90 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x800D6C78 } else { 0x800D6CA0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D6CA0 => {
                cyc += 5;
                p.r[17] = 0x00000000;
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801AB820;
                p.r[19] = 0x801AB820;
                p.r[18] = 0x00000000;
                cur_pc = 0x800D6CB4;
            }
            0x800D6CB4 => {
                cyc += 2;
                p.r[31] = 0x800D6CBC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D6CBC => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D6CCC } else { 0x800D6CC8 };
            }
            0x800D6CC8 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x000003FF);
                cur_pc = 0x800D6CCC;
            }
            0x800D6CCC => {
                cyc += 23;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162800;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 10) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x0000004B;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000C8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r[19].wrapping_add(0x0000000C);
                p.r[2] = p.r[17] << 3;
                p.r[6] = 0x80160000;
                p.r[6] = 0x801627E8;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180A30;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.r[31] = 0x800D6D28;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800D6D28 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D6CB4 } else { 0x800D6D34 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D6D34 => {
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
            0x800D6D54 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[5] = 0x00000051;
                p.r[6] = 0x00000051;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800D6D74;
                p.r[7] = 0x0000000F;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6d74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6D74 => {
                cyc += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE07];
                p.r[5] = p.r[2];
                p.r[6] = p.r[16];
                p.r[31] = 0x800D6D8C;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800D6D8C => {
                cyc += 23;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE0B];
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE0C];
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE0D];
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6DE8 => {
                cyc += 18;
                p.r[2] = 0xFFFFE800;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0C, p.r[2]);
                p.r[2] = 0x000000F0;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0B, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0D, p.r[2]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0E, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0E, 16, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0F, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE07, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6E30 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AB820;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[5], p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6E4C => {
                cyc += 29;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE07];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x00000C80;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801AB810;
                p.r[2] = 0xFFFFE800;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8_ram(0x6AE04, 0, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0C, p.r[2]);
                p.r[2] = 0x000000F0;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AE04, 16, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0B, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE0D, p.r[2]);
                p.w16_ram(0x6AE0E, 0, 0u32 as u16);
                p.r[16] = 0x801AB838;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0E, 16, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE0F, 0, 0u32 as u16);
                p.w32(p.r[3].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800D6EC0;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D6EC0 => {
                cyc += 5;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6AE07];
                p.r[4] = p.r[16];
                p.r[31] = 0x800D6ED4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800D6ED4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6EE8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000530), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6EF4 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000534), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6F00 => {
                cyc += 3;
                p.r[2] = 0x000008FD;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2302 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D6FCC; return; }
                cur_pc = 0x800D6F0C;
            }
            0x800D6F0C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000089A;
                cur_pc = if b_taken { 0x800D6F48 } else { 0x800D6F14 };
            }
            0x800D6F14 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2203 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D6F90; return; }
                cur_pc = 0x800D6F1C;
            }
            0x800D6F1C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000899;
                cur_pc = if b_taken { 0x800D6F34 } else { 0x800D6F24 };
            }
            0x800D6F24 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x800D6F80 } else { 0x800D6F2C };
            }
            0x800D6F2C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D6FD0; return;
            }
            0x800D6F34 => {
                cyc += 3;
                p.r[2] = 0x000008A0;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D6F9C; return; }
                cur_pc = 0x800D6F40;
            }
            0x800D6F40 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D6FD0; return;
            }
            0x800D6F48 => {
                cyc += 3;
                p.r[2] = 0x00000912;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2323 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D6FB4; return; }
                cur_pc = 0x800D6F54;
            }
            0x800D6F54 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000911;
                cur_pc = if b_taken { 0x800D6F6C } else { 0x800D6F5C };
            }
            0x800D6F5C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D6FA8; return; }
                cur_pc = 0x800D6F64;
            }
            0x800D6F64 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D6FD0; return;
            }
            0x800D6F6C => {
                cyc += 3;
                p.r[2] = 0x00000916;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D6FC0; return; }
                cur_pc = 0x800D6F78;
            }
            0x800D6F78 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D6FD0; return;
            }
            0x800D6F80 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000068), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000078), p.r[4]);
                p.cycles = cyc; p.pc = 0x800D6FD0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6f90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D6F90 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000006C), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6F9C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000070), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6FA8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000080), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6FB4 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000084), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6FC0 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000007C), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6FCC => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000088), p.r[4]);
                cur_pc = 0x800D6FD0;
            }
            0x800D6FD0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D6FD8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[31] = 0x800D7018;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x800D7018 => {
                cyc += 2;
                p.r[31] = 0x800D7020;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x800D7020 => {
                cyc += 3;
                p.r[18] = 0x00000000;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[30] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D7384; return; }
                cur_pc = 0x800D702C;
            }
            0x800D702C => {
                cyc += 4;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[16] = p.r[10].wrapping_add(0x00000001);
                p.r[23] = 0x00000001;
                cur_pc = 0x800D703C;
            }
            0x800D703C => {
                cyc += 2;
                p.r[31] = 0x800D7044;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800D7044 => {
                cyc += 5;
                p.r[19] = p.r[2];
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D7070 } else { 0x800D7058 };
            }
            0x800D7058 => {
                cyc += 2;
                p.r[31] = 0x800D7060;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7060 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7374; return; }
                cur_pc = 0x800D7070;
            }
            0x800D7070 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[19].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D709C } else { 0x800D7098 };
            }
            0x800D7098 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D709C;
            }
            0x800D709C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D70AC } else { 0x800D70A8 };
            }
            0x800D70A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D70AC;
            }
            0x800D70AC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D70BC } else { 0x800D70B8 };
            }
            0x800D70B8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D70BC;
            }
            0x800D70BC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D70F8; return; }
                cur_pc = 0x800D70C8;
            }
            0x800D70C8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D70E4; return; }
                cur_pc = 0x800D70E0;
            }
            0x800D70E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D70E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d70e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D70E4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D71A0 } else { 0x800D70F0 };
            }
            0x800D70F0 => {
                cyc += 2;
                cur_pc = 0x800D7120;
            }
            0x800D70F8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7114 } else { 0x800D7110 };
            }
            0x800D7110 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7114;
            }
            0x800D7114 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D71A0 } else { 0x800D7120 };
            }
            0x800D7120 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7140 } else { 0x800D713C };
            }
            0x800D713C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7140;
            }
            0x800D7140 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7150 } else { 0x800D714C };
            }
            0x800D714C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7150;
            }
            0x800D7150 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D716C } else { 0x800D715C };
            }
            0x800D715C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D717C;
            }
            0x800D716C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D717C;
            }
            0x800D717C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7188 } else { 0x800D7184 };
            }
            0x800D7184 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7188;
            }
            0x800D7188 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D71CC } else { 0x800D7198 };
            }
            0x800D7198 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D7378; return;
            }
            0x800D71A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D71BC } else { 0x800D71B8 };
            }
            0x800D71B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D71BC;
            }
            0x800D71BC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7374; return; }
                cur_pc = 0x800D71CC;
            }
            0x800D71CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[21];
                p.r[2] = 0x0000000E;
                if b_taken { p.cycles = cyc; p.pc = 0x800D735C; return; }
                cur_pc = 0x800D71DC;
            }
            0x800D71DC => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x0000000F;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7278; return; }
                cur_pc = 0x800D71E4;
            }
            0x800D71E4 => {
                cyc += 2;
                p.r[31] = 0x800D71EC;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D71EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7264; return; }
                cur_pc = 0x800D71FC;
            }
            0x800D71FC => {
                cyc += 2;
                p.r[31] = 0x800D7204;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7204(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7204 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D7264 } else { 0x800D7214 };
            }
            0x800D7214 => {
                cyc += 2;
                p.r[31] = 0x800D721C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D721C => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.w8(p.r[2].wrapping_add(0x000000A9), p.r[23] as u8);
                p.r[31] = 0x800D722C;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D722C => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[3] = 0x0000012C;
                p.w16(p.r[2].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[31] = 0x800D7240;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7240 => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.w16(p.r[2].wrapping_add(0x00000168), p.r[23] as u16);
                p.r[31] = 0x800D7250;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7250 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[31] = 0x800D725C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124C00; return;
            }
            0x800D725C => {
                cyc += 2;
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D7278;
            }
            0x800D7264 => {
                cyc += 2;
                p.r[31] = 0x800D726C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D726C => {
                cyc += 3;
                p.r[3] = 0x0000012C;
                p.w16(p.r[2].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D7278;
            }
            0x800D7278 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x0000002F;
                cur_pc = if b_taken { 0x800D7288 } else { 0x800D7280 };
            }
            0x800D7280 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x00000014;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7330; return; }
                cur_pc = 0x800D7288;
            }
            0x800D7288 => {
                cyc += 2;
                p.r[31] = 0x800D7290;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7290 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7320; return; }
                cur_pc = 0x800D72A0;
            }
            0x800D72A0 => {
                cyc += 2;
                p.r[31] = 0x800D72A8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D72A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7320; return; }
                cur_pc = 0x800D72B8;
            }
            0x800D72B8 => {
                cyc += 2;
                p.r[31] = 0x800D72C0;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D72C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7320; return; }
                cur_pc = 0x800D72D0;
            }
            0x800D72D0 => {
                cyc += 2;
                p.r[31] = 0x800D72D8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D72D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7320; return; }
                cur_pc = 0x800D72E8;
            }
            0x800D72E8 => {
                cyc += 2;
                p.r[31] = 0x800D72F0;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D72F0 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[3] = 0x00000001;
                p.w8(p.r[2].wrapping_add(0x000000B6), p.r[3] as u8);
                p.r[31] = 0x800D7304;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7304 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x800D7310;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7310 => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x800D731C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x800D731C => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D7320; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7320(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7320 => {
                cyc += 2;
                p.r[31] = 0x800D7328;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7328 => {
                cyc += 2;
                p.w16(p.r[2].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[2] = 0x00000014;
                cur_pc = 0x800D7330;
            }
            0x800D7330 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                cur_pc = if b_taken { 0x800D7368 } else { 0x800D7338 };
            }
            0x800D7338 => {
                cyc += 2;
                p.r[31] = 0x800D7340;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800D7340 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800D7354;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800D7354 => {
                cyc += 2;
                cur_pc = 0x800D7368;
            }
            0x800D735C => {
                cyc += 3;
                p.r[2] = 0x00000033;
                let b_taken = p.r[20] != p.r[2];
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x800D7378 } else { 0x800D7368 };
            }
            0x800D7368 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000118));
                p.cycles = cyc; p.pc = 0x800D7990; return;
            }
            0x800D7374 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800D7378;
            }
            0x800D7378 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D703C; return; }
                cur_pc = 0x800D7384;
            }
            0x800D7384 => {
                cyc += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7618; return; }
                cur_pc = 0x800D738C;
            }
            0x800D738C => {
                cyc += 1;
                p.r[22] = 0x00000001;
                cur_pc = 0x800D7390;
            }
            0x800D7390 => {
                cyc += 2;
                p.r[31] = 0x800D7398;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800D7398 => {
                cyc += 3;
                p.r[19] = p.r[2];
                p.r[31] = 0x800D73A4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800D73A4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2];
                cur_pc = if b_taken { 0x800D73C4 } else { 0x800D73B4 };
            }
            0x800D73B4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7608; return; }
                cur_pc = 0x800D73C4;
            }
            0x800D73C4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000118));
                p.r[2] = p.r[2] ^ 0xF0;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = p.r[3] == p.r[21];
                p.r[5] = p.r[2] & 0x19;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7608; return; }
                cur_pc = 0x800D73E0;
            }
            0x800D73E0 => {
                cyc += 12;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[4] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                p.r[2] = p.r[10].wrapping_add(0x00000001);
                p.r[7] = p.r[2].wrapping_add(p.r[5]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[19].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7414 } else { 0x800D7410 };
            }
            0x800D7410 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D7414;
            }
            0x800D7414 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7424 } else { 0x800D7420 };
            }
            0x800D7420 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7424;
            }
            0x800D7424 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7434 } else { 0x800D7430 };
            }
            0x800D7430 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7434;
            }
            0x800D7434 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D7470 } else { 0x800D7440 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7440(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7440 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D745C } else { 0x800D7458 };
            }
            0x800D7458 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D745C;
            }
            0x800D745C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7518 } else { 0x800D7468 };
            }
            0x800D7468 => {
                cyc += 2;
                cur_pc = 0x800D7498;
            }
            0x800D7470 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D748C } else { 0x800D7488 };
            }
            0x800D7488 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D748C;
            }
            0x800D748C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7518 } else { 0x800D7498 };
            }
            0x800D7498 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D74B8 } else { 0x800D74B4 };
            }
            0x800D74B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D74B8;
            }
            0x800D74B8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D74C8 } else { 0x800D74C4 };
            }
            0x800D74C4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D74C8;
            }
            0x800D74C8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D74E4 } else { 0x800D74D4 };
            }
            0x800D74D4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D74F4;
            }
            0x800D74E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D74F4;
            }
            0x800D74F4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7500 } else { 0x800D74FC };
            }
            0x800D74FC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7500;
            }
            0x800D7500 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000E;
                cur_pc = if b_taken { 0x800D7544 } else { 0x800D7510 };
            }
            0x800D7510 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D760C; return;
            }
            0x800D7518 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7534 } else { 0x800D7530 };
            }
            0x800D7530 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7534;
            }
            0x800D7534 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000000E;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7608; return; }
                cur_pc = 0x800D7544;
            }
            0x800D7544 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x0000000F;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7588; return; }
                cur_pc = 0x800D754C;
            }
            0x800D754C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000012C;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7580; return; }
                cur_pc = 0x800D755C;
            }
            0x800D755C => {
                cyc += 7;
                p.w8(p.r[16].wrapping_add(0x00000079), p.r[22] as u8);
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000518), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x0000051A), 0u32 as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800D7578;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124C00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7578(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7578 => {
                cyc += 2;
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D7588;
            }
            0x800D7580 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D7588;
            }
            0x800D7588 => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x0000002F;
                cur_pc = if b_taken { 0x800D7598 } else { 0x800D7590 };
            }
            0x800D7590 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0x00000014;
                cur_pc = if b_taken { 0x800D75E8 } else { 0x800D7598 };
            }
            0x800D7598 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D75E0 } else { 0x800D75A8 };
            }
            0x800D75A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D75E0 } else { 0x800D75B8 };
            }
            0x800D75B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x0000073C);
                cur_pc = if b_taken { 0x800D75E0 } else { 0x800D75C8 };
            }
            0x800D75C8 => {
                cyc += 5;
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000086), p.r[2] as u8);
                p.r[31] = 0x800D75DC;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x800D75DC => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x0000084C), p.r[2]);
                cur_pc = 0x800D75E0;
            }
            0x800D75E0 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[2] = 0x00000014;
                cur_pc = 0x800D75E8;
            }
            0x800D75E8 => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D7368; return; }
                cur_pc = 0x800D75F0;
            }
            0x800D75F0 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800D7600;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800D7600 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D7368; return;
            }
            0x800D7608 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800D760C;
            }
            0x800D760C => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7390; return; }
                cur_pc = 0x800D7618;
            }
            0x800D7618 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D77D0; return; }
                cur_pc = 0x800D7624;
            }
            0x800D7624 => {
                cyc += 2;
                p.r[31] = 0x800D762C;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            0x800D762C => {
                cyc += 3;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[7] = p.r[2];
                p.r[8] = p.r[10].wrapping_add(0x00000001);
                cur_pc = 0x800D7638;
            }
            0x800D7638 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D77C0; return; }
                cur_pc = 0x800D764C;
            }
            0x800D764C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[7]) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[21]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800D77C0; return; }
                cur_pc = 0x800D7664;
            }
            0x800D7664 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7690 } else { 0x800D768C };
            }
            0x800D768C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D7690;
            }
            0x800D7690 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D76A0; return; }
                cur_pc = 0x800D769C;
            }
            0x800D769C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D76A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d76a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D76A0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D76B0 } else { 0x800D76AC };
            }
            0x800D76AC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D76B0;
            }
            0x800D76B0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D76EC } else { 0x800D76BC };
            }
            0x800D76BC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D76D8 } else { 0x800D76D4 };
            }
            0x800D76D4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D76D8;
            }
            0x800D76D8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7794 } else { 0x800D76E4 };
            }
            0x800D76E4 => {
                cyc += 2;
                cur_pc = 0x800D7714;
            }
            0x800D76EC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7708 } else { 0x800D7704 };
            }
            0x800D7704 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7708;
            }
            0x800D7708 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7794 } else { 0x800D7714 };
            }
            0x800D7714 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7734 } else { 0x800D7730 };
            }
            0x800D7730 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7734;
            }
            0x800D7734 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7744 } else { 0x800D7740 };
            }
            0x800D7740 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7744;
            }
            0x800D7744 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7760 } else { 0x800D7750 };
            }
            0x800D7750 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D7770;
            }
            0x800D7760 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D7770;
            }
            0x800D7770 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D777C } else { 0x800D7778 };
            }
            0x800D7778 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D777C;
            }
            0x800D777C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x000001F4);
                if b_taken { p.cycles = cyc; p.pc = 0x800D7990; return; }
                cur_pc = 0x800D778C;
            }
            0x800D778C => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D77C4; return;
            }
            0x800D7794 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D77B0 } else { 0x800D77AC };
            }
            0x800D77AC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D77B0;
            }
            0x800D77B0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x000001F4);
                p.cycles = cyc; p.pc = if b_taken { 0x800D7990 } else { 0x800D77C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d77c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D77C0 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800D77C4;
            }
            0x800D77C4 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000014);
                if b_taken { p.cycles = cyc; p.pc = 0x800D7638; return; }
                cur_pc = 0x800D77D0;
            }
            0x800D77D0 => {
                cyc += 2;
                p.r[31] = 0x800D77D8;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x800D77D8 => {
                cyc += 3;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[8] = p.r[2];
                p.r[9] = p.r[10].wrapping_add(0x00000001);
                cur_pc = 0x800D77E4;
            }
            0x800D77E4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800D797C; return; }
                cur_pc = 0x800D77FC;
            }
            0x800D77FC => {
                cyc += 6;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800D797C; return; }
                cur_pc = 0x800D7814;
            }
            0x800D7814 => {
                cyc += 11;
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7844 } else { 0x800D7840 };
            }
            0x800D7840 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D7844;
            }
            0x800D7844 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7854 } else { 0x800D7850 };
            }
            0x800D7850 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7854;
            }
            0x800D7854 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7864 } else { 0x800D7860 };
            }
            0x800D7860 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7864;
            }
            0x800D7864 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D78A0 } else { 0x800D7870 };
            }
            0x800D7870 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D788C } else { 0x800D7888 };
            }
            0x800D7888 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D788C;
            }
            0x800D788C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D794C; return; }
                cur_pc = 0x800D7898;
            }
            0x800D7898 => {
                cyc += 2;
                cur_pc = 0x800D78C8;
            }
            0x800D78A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D78BC } else { 0x800D78B8 };
            }
            0x800D78B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D78BC;
            }
            0x800D78BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D794C; return; }
                cur_pc = 0x800D78C8;
            }
            0x800D78C8 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D78EC } else { 0x800D78E8 };
            }
            0x800D78E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D78EC;
            }
            0x800D78EC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D78FC; return; }
                cur_pc = 0x800D78F8;
            }
            0x800D78F8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D78FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d78fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D78FC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7918 } else { 0x800D7908 };
            }
            0x800D7908 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D7928;
            }
            0x800D7918 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D7928;
            }
            0x800D7928 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7934 } else { 0x800D7930 };
            }
            0x800D7930 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7934;
            }
            0x800D7934 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00001770);
                cur_pc = if b_taken { 0x800D7990 } else { 0x800D7944 };
            }
            0x800D7944 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800D7980;
            }
            0x800D794C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D796C } else { 0x800D7968 };
            }
            0x800D7968 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D796C;
            }
            0x800D796C => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00001770);
                cur_pc = if b_taken { 0x800D7990 } else { 0x800D797C };
            }
            0x800D797C => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800D7980;
            }
            0x800D7980 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x800D77E4; return; }
                cur_pc = 0x800D798C;
            }
            0x800D798C => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x800D7990;
            }
            0x800D7990 => {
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
            0x800D79C4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D79D4;
                p.cycles = cyc; p.pc = 0x800D7A28; return;
            }
            0x800D79D4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                p.r[3] = 0x00000000;
                cur_pc = 0x800D79E0;
            }
            0x800D79E0 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[5] as u16);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7A04 } else { 0x800D7A00 };
            }
            0x800D7A00 => {
                cyc += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x800D7A04;
            }
            0x800D7A04 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x000003D4);
                cur_pc = if b_taken { 0x800D79E0 } else { 0x800D7A14 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D7A14 => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x0000008C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D7A28 => {
                cyc += 1;
                p.r[2] = 0x00000924;
                cur_pc = 0x800D7A2C;
            }
            0x800D7A2C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000014C0), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC4);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7A2C } else { 0x800D7A44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D7A44 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D7A4C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x800D7A84;
                p.r[4] = 0x00000028;
                p.cycles = cyc; p.pc = 0x800D876C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7a84(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7A84 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 4;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7E0C; return; }
                cur_pc = 0x800D7A90;
            }
            0x800D7A90 => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80181498;
                p.r[6] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7AB8 } else { 0x800D7AB4 };
            }
            0x800D7AB4 => {
                cyc += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                cur_pc = 0x800D7AB8;
            }
            0x800D7AB8 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7AC4 } else { 0x800D7AC0 };
            }
            0x800D7AC0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7AC4;
            }
            0x800D7AC4 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7AD0 } else { 0x800D7ACC };
            }
            0x800D7ACC => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D7AD0;
            }
            0x800D7AD0 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                cur_pc = if b_taken { 0x800D7B04 } else { 0x800D7ADC };
            }
            0x800D7ADC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7AF0 } else { 0x800D7AEC };
            }
            0x800D7AEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7AF0;
            }
            0x800D7AF0 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7B68 } else { 0x800D7AFC };
            }
            0x800D7AFC => {
                cyc += 2;
                cur_pc = 0x800D7B24;
            }
            0x800D7B04 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7B18 } else { 0x800D7B14 };
            }
            0x800D7B14 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7B18;
            }
            0x800D7B18 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D7B68 } else { 0x800D7B24 };
            }
            0x800D7B24 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7B38 } else { 0x800D7B34 };
            }
            0x800D7B34 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D7B38;
            }
            0x800D7B38 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D7B44 } else { 0x800D7B40 };
            }
            0x800D7B40 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D7B44;
            }
            0x800D7B44 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800D7B5C } else { 0x800D7B50 };
            }
            0x800D7B50 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                cur_pc = 0x800D7B6C;
            }
            0x800D7B5C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                cur_pc = 0x800D7B6C;
            }
            0x800D7B68 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[16]);
                cur_pc = 0x800D7B6C;
            }
            0x800D7B6C => {
                cyc += 3;
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x800D7B7C } else { 0x800D7B78 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7b78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7B78 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D7B7C;
            }
            0x800D7B7C => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D7B88 } else { 0x800D7B84 };
            }
            0x800D7B84 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x800D7B88;
            }
            0x800D7B88 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                cur_pc = if b_taken { 0x800D7C80 } else { 0x800D7B90 };
            }
            0x800D7B90 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[16]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7BBC } else { 0x800D7BB8 };
            }
            0x800D7BB8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7BB8); return;
            }
            0x800D7BBC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D7BD4 } else { 0x800D7BC8 };
            }
            0x800D7BC8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D7BD4 } else { 0x800D7BD0 };
            }
            0x800D7BD0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7BD0); return;
            }
            0x800D7BD4 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7C0C } else { 0x800D7C08 };
            }
            0x800D7C08 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7C08); return;
            }
            0x800D7C0C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D7C24 } else { 0x800D7C18 };
            }
            0x800D7C18 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D7C24 } else { 0x800D7C20 };
            }
            0x800D7C20 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7C20); return;
            }
            0x800D7C24 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7C5C } else { 0x800D7C58 };
            }
            0x800D7C58 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7C58); return;
            }
            0x800D7C5C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D7C74 } else { 0x800D7C68 };
            }
            0x800D7C68 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D7C74 } else { 0x800D7C70 };
            }
            0x800D7C70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7C70); return;
            }
            0x800D7C74 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D7D84; return;
            }
            0x800D7C80 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[16]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7CAC } else { 0x800D7CA8 };
            }
            0x800D7CA8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7CA8); return;
            }
            0x800D7CAC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7CC4; return; }
                cur_pc = 0x800D7CB8;
            }
            0x800D7CB8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800D7CC4 } else { 0x800D7CC0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7cc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7CC0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7CC0); return;
            }
            0x800D7CC4 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7CFC } else { 0x800D7CF8 };
            }
            0x800D7CF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7CF8); return;
            }
            0x800D7CFC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D7D14 } else { 0x800D7D08 };
            }
            0x800D7D08 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D7D14 } else { 0x800D7D10 };
            }
            0x800D7D10 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7D10); return;
            }
            0x800D7D14 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800D7D4C } else { 0x800D7D48 };
            }
            0x800D7D48 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7D48); return;
            }
            0x800D7D4C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D7D64 } else { 0x800D7D58 };
            }
            0x800D7D58 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D7D64 } else { 0x800D7D60 };
            }
            0x800D7D60 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D7D60); return;
            }
            0x800D7D64 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000C;
                cur_pc = if b_taken { 0x800D7D88 } else { 0x800D7D7C };
            }
            0x800D7D7C => {
                cyc += 2;
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D7D88;
            }
            0x800D7D84 => {
                cyc += 1;
                p.r[2] = 0x0000000C;
                cur_pc = 0x800D7D88;
            }
            0x800D7D88 => {
                cyc += 33;
                p.w32(p.r[5].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.w32(p.r[5].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.w32(p.r[5].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w32(p.r[5].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000024), p.r[18]);
                p.w8(p.r[5].wrapping_add(0x00000034), p.r[19] as u8);
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000002C), p.r[20]);
                p.w32(p.r[5].wrapping_add(0x00000038), 0u32);
                cur_pc = 0x800D7E0C;
            }
            0x800D7E0C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D7E30 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.r[19] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                cur_pc = 0x800D7E60;
            }
            0x800D7E60 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D81F8; return; }
                cur_pc = 0x800D7E78;
            }
            0x800D7E78 => {
                cyc += 40;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181498;
                p.r[16] = p.r[20].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[18] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800D7F18;
            }
            0x800D7F18 => {
                cyc += 35;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D7FB4; return; }
                cur_pc = 0x800D7FA4;
            }
            0x800D7FA4 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800D7FC0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7fb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D7FB4 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0x00000005;
                cur_pc = 0x800D7FC0;
            }
            0x800D7FC0 => {
                cyc += 2;
                p.r[31] = 0x800D7FC8;
                p.r[7] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D6FD8; return;
            }
            0x800D7FC8 => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800D7FE8 } else { 0x800D7FE0 };
            }
            0x800D7FE0 => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x00000030), 0u32);
                p.r[2] = 0x00000002;
                cur_pc = 0x800D7FE8;
            }
            0x800D7FE8 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D80F4; return; }
                cur_pc = 0x800D7FF0;
            }
            0x800D7FF0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D80F4 } else { 0x800D8000 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

